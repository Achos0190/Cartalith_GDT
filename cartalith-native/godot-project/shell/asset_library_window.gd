extends AcceptDialog
class_name AssetLibraryWindow

## §8's Asset library window (`DCC_SHELL_SPEC.md` §2.3/§8) -- Assets ▸
## ⧉ Asset library / ▦ Sprite sheet slicer's actual destination. Replaces
## v2.10's `#assetLibrary`.
##
## ## 2026-08-20: rebuilt against the design canvas, not against §8's prose
##
## The first version of this file was written from `DCC_SHELL_SPEC.md` §8's
## *description* of the window, before the engine bindings existed; the real
## `#[func]`s were then wired into that shape. The result was functionally
## complete and visually wrong -- default Godot buttons and option buttons on a
## floating 1180×760 dialog, a pack-metadata row bolted to the top, the family
## rail opening with a 90 px prose paragraph, batch actions as a row of filled
## slabs, tile captions floating outside their tiles, and an inspector that was
## a stack of label/value pairs. The 2026-08-20 visual sweep passed it by
## checking that the controls *worked*, which is not the same test.
##
## This file is now laid out from `design/Cartalith DCC Shell.dc.html`'s own
## `Asset library window 1920` screen, read as a literal spec: a full-bleed
## workspace window (borderless, sized under the app menu bar -- the mockup's
## "map hidden while open"), a 34 px window bar of outline chips, a 266 px
## family rail, a 6-column slot grid, a 330 px slot inspector and a 26 px
## status line. Every number below -- band heights, rail/inspector widths,
## paddings, the 76 px tile art band, the 56 px variant tiles, the 20 px
## swatches, the two 274/760 slicer columns -- is off that canvas. Every colour
## is a `DccTheme` token; the canvas and the theme share one palette, so no hex
## appears here.
##
## Four engine realities the mockup does not know about, kept rather than
## re-drawn (each is a recorded, disclosed decision -- see `GUI_GAP_REGISTER.md`):
##
## - **AS-16 · nine families, not 24.** §8 says "24 families… Settlements,
##   Terrain, Cartography, plus Collections." `cartalith-assets/src/slots.rs` +
##   `library.rs` define **nine** -- the reference's eight (`textures`, `biomes`,
##   `terrains`, `icons`, `settlement`, `trait`, `poi`, `custom`, recorded in
##   `ASSET_LIBRARY_SCOPE.md` §1 when Phase 4's engine side was built) plus the
##   port's own `seamarks` (`Family::ALL`). The rail keeps
##   the mockup's *visual grammar* (group headers, `code · name · filled/
##   capacity`, accent when incomplete) and lists the real nine; the FAMILIES
##   band's own tooltip carries the disclosure the old prose paragraph carried.
## - **AS-15 · anchor is family-level.** The mockup draws a per-slot
##   top/centre/base segmented control. `Family` fixes the anchor for every slot
##   in it, so the segment is drawn, the real one is lit, and the other two are
##   disabled with that reason.
## - **AS-14 · variants are weighted at render time.** There is no "active
##   variant", so the VARIANTS strip selects which one the *preview* shows and
##   says nothing about which one the map draws.
## - **Per-item scale/pan is writable (AS-07, closed 2026-08-23).** The mockup's
##   Scale/Fit/Reset row is live: `as_set_item_transform` writes scale and pan,
##   `as_reset_item_transform` does Fit/Reset, and Replace… and + Variant are
##   real (`as_import_item` / `as_remove_item`). Pan is two SpinBoxes, not a drag.
##
## ## What is real vs. disclosed gap, control by control
##
## `GUI_GAP_REGISTER.md` rows AS-01..AS-08/AS-13/DM-05: `cartalith-godot`
## carries a real, live Asset Library authoring session
## (`asset_bridge::AssetLibrarySession`, a `WorldGen` field that survives a
## re-generate like `travel_library` does) behind an `as_*` `#[func]` surface.
##
## - **Real**: the family list, slot ids/titles, anchor/bake-size/variant
##   metadata, search/sort, the zoom control, the preview-background swatches,
##   Import asset pack .zip… (which since AP-1 also opens the pack into this
##   library, `as_import_pack`; Assets ▸ Open pack in library… does only that,
##   leaving the map alone -- `open_pack_bytes`), Import image… into the focused slot
##   (`as_import_item`/`as_add_custom_slot`), per-slot fill state and a real
##   baked thumbnail for every filled slot (`as_family_slots`/
##   `as_thumbnail_png`), the inspector's file/scale/tags readout
##   (`as_slot_summary`/`as_item_summary`), pack metadata (`as_pack_info`/
##   `as_set_pack_info`), the five batch operations (`as_batch_tag`/`collect`/
##   `rename`/`duplicate`/`delete`) -- batch Rename honestly split: a custom
##   slot is renamed for real, a frozen slot instead renames its *item
##   variants* (frozen slot names are engine constants, `slot_title`, not
##   editable -- AS-06), Validate (`as_validate`), Clear library…
##   (`as_clear_library`), Export pack .zip… (`as_export_pack_bytes`, bytes
##   written here via `FileAccess`) and Apply to map (`as_apply_to_map`, the
##   reference's own `applyToMap()`).
## - **Real, since the slicer pass (AS-09/AS-10/AS-11)**: the sprite-sheet
##   slicer, end to end. `cartalith-assets::slicer` carries a golden-verified
##   port of the reference's `SpriteSheetImporter` -- `computeCells` (whose
##   spacing is a *half-gutter on interior edges*, not a pitch), `cropCell`,
##   `applyChroma` and `isBlank`'s alpha>8 threshold -- and `as_load_sheet`/
##   `as_slice_preview`/`as_slice_apply` expose it. The `N cells detected · M
##   non-empty` readout is the engine's real detection pass; the grid overlay
##   draws engine-computed spans, so it shows the exact rectangles the slice
##   cuts; slicing is non-destructive. Two honest notes: *Trim transparent
##   edges* is a **port-side addition** (§8 asks for it, the reference has
##   `background → transparent` chroma keying instead, which is also wired
##   here), and *Assign to family / Fill from* is §8's framing of what the
##   reference expresses as a flat target-slot dropdown.
## - **Real, since the Collections/drag-and-drop/slicer-interaction pass**:
##   a Collections rail row (`as_collections`, `_refresh_collections_rail`)
##   listing every real collection with its member count, selectable into a
##   collection-scoped grid view (`_refresh_grid_collection`); in-app
##   drag-and-drop of one or more selected tiles onto a Collections row to add
##   them (`SlotCell._get_drag_data` / `CollectionRow._can_drop_data`/
##   `_drop_data`, real Godot virtuals, calling the same `as_batch_collect`
##   the Collect… prompt does); and the slicer's pan (wheel-zoom centred on
##   the cursor, middle-drag to pan), click-to-select-a-cell (a real picker/
##   highlight), and a draggable handle on the grid's own Margin boundary
##   (`SheetPreview`, AS-17).
## - **Real, since the AS-07/AS-12/AS-17 closeout pass (2026-08-23)**: per-item
##   scale (`as_set_item_transform`) and pan (two SpinBoxes -- no headless-safe
##   drag-to-pan equivalent, so this port exposes the same value a different,
##   smaller way rather than not at all) with real Fit/Reset
##   (`as_reset_item_transform`); a slot-less "Unassigned imports" holding
##   bucket (`UNASSIGNED_SET`, ordinary custom slots the footer's Import
##   image… lands in when no slot is focused, per `DCC_SHELL_SPEC.md` §8);
##   `cartalith_assets::SliceGrid::with_lines`/`move_line` giving the engine's
##   grid genuine per-interior-line positions (still uniform by default, now
##   draggable off it -- `SheetPreview`'s vertical/horizontal line handles,
##   `as_slicer_move_line`); and cell-scoped slicing, `as_slice_apply`'s new
##   `only_cell` narrowing a slice to the one selected cell instead of the
##   whole sheet.
## - **Disclosed gap**: dragging a file from OUTSIDE Godot onto a slot to fill
##   it. Godot's two drag-and-drop systems really are unrelated -- an OS file
##   drop reaches `Window.files_dropped` and never a Control's
##   `_can_drop_data`/`_drop_data` -- but that makes a slot the wrong *listener*,
##   not an impossible target: `open_project_dialog.gd`, an `AcceptDialog`
##   subclass exactly like this window, already accepts OS drops through
##   `files_dropped`. What is missing is the second half: hit-testing the drop
##   position against the slot grid and choosing between the focused slot and
##   Unassigned imports. Unscheduled, so the hint still points at Import
##   image…, but it is a nameable job rather than a wall; there is no engine
##   primitive to *move* an already-assigned item into Unassigned imports
##   (only into/out of a Collection), so that bucket is reachable from imports
##   only, not from reassigning existing art.
##
## Every disabled control below carries its reason as a tooltip, the same
## `_todo()`-with-tooltip convention `menus.gd` uses at the menu level.

# ---------------------------------------------------------------------------
# The real family list (`cartalith-assets::slots`/`library`, verbatim ids)
# ---------------------------------------------------------------------------

## The nine real asset families, in rail order, mirroring `cartalith-assets`
## `Family::ALL` (`slots.rs` / `library.rs`). Each entry: `key` (engine family id),
## `code` (rail/tile code prefix), `title`, `group` (rail section, see
## `GROUP_ORDER`), `anchor` (`Family::anchor`: none/center/bottom), `texture`
## (opaque seamless tile vs RGBA icon), `size` (bake edge in px: 512 for textures,
## 256 for icons, the reference's bake sizes) and the frozen `slots` id list. The
## `custom` family has no frozen list; its slots come live from `as_family_slots`.
## Must never drift from the engine's vocabulary: a slot id here that the engine
## lacks is a tile that can never fill.
const FAMILIES: Array[Dictionary] = [
	{"key": "textures", "code": "TX", "title": "Splat channels", "group": "Ground textures",
		"anchor": "none", "texture": true, "size": 512,
		"slots": ["grass", "rock", "sand", "snow", "wetland", "canopy", "parchment"]},
	{"key": "biomes", "code": "BI", "title": "Biome textures", "group": "Ground textures",
		"anchor": "none", "texture": true, "size": 512,
		"slots": ["coastal", "temperate_forest", "mediterranean", "wetlands", "steppe",
			"jungle", "boreal", "mountain", "cold_desert", "hot_desert", "tundra",
			"ruined", "hills", "lake_river", "ocean"]},
	{"key": "terrains", "code": "TR", "title": "Terrain textures", "group": "Ground textures",
		"anchor": "none", "texture": true, "size": 512,
		"slots": ["paved", "dirt", "hardpack", "plains", "forest_path", "hills", "rocky",
			"mtn_pass", "mtn_trail", "swamp", "deep_sand", "snow", "ruins"]},
	{"key": "icons", "code": "IC", "title": "Feature icons", "group": "Feature icons",
		"anchor": "bottom", "texture": false, "size": 256,
		"slots": ["mountain", "hill", "tree_conifer", "tree_broadleaf", "tree_rainforest",
			"tree_savanna", "tree_wetland", "shrub", "cactus", "boulder"]},
	{"key": "settlement", "code": "SC", "title": "Settlement pins", "group": "Structures",
		"anchor": "center", "texture": false, "size": 256,
		"slots": ["hamlet", "village", "town", "city", "capital", "monastery",
			"fortress", "university", "industrial"]},
	{"key": "trait", "code": "ST", "title": "Settlement traits", "group": "Structures",
		"anchor": "center", "texture": false, "size": 256,
		"slots": ["fortified", "mining", "port", "administrative", "trade_hub",
			"military", "religious"]},
	{"key": "poi", "code": "PI", "title": "Pin icons", "group": "Structures",  ## Ruling IU item 7: "Pin icons" (was "Pins" from P-12/IA-6, "Points of interest" before), so it is not the `pins` category below; the key stays `poi`
		## The Library's own 10-slot `poi` vocabulary (`lake`/`bridge`
		## included) -- not the narrower 8-slot `PACK_POI_SLOTS` a pack
		## *imports* against. `library.rs`'s own doc comment: those two "can
		## be authored... but never load" (no engine POI kind to attach to).
		"anchor": "center", "texture": false, "size": 256,
		"slots": ["ruin", "landmark", "mountain_peak", "lake", "named_forest",
			"battlefield", "shrine", "cave", "bridge", "other"]},
	## The port's ninth family, added by owner ruling so the placement
	## vocabulary's SEA MARKS has real slots (`slots.rs::PACK_SEAMARK_SLOTS`,
	## `Family::SeaMark`, centre-anchored). Missing from this list until
	## 2026-09-24, so a pack could fill these slots but the window could not show them.
	{"key": "seamarks", "code": "SM", "title": "Sea marks", "group": "Structures",
		"anchor": "center", "texture": false, "size": 256,
		"slots": ["lighthouse", "beacon", "buoy", "anchorage", "shipwreck", "reef",
			"shoal", "whirlpool"]},
	{"key": "custom", "code": "CU", "title": "Custom icons", "group": "Custom",
		"anchor": "center", "texture": false, "size": 256, "custom": true, "slots": []},
	## Ruling FP: the user's own map pins. **Not a ninth engine family**: it is the open Custom family's reserved set `Pins`
	## (`cartalith_assets::pins::PINS_SET`), shown as its own category so a pin has a name and a colour and appears in the pin
	## palette's Custom category. `_family_slots` splits the one engine list in two, so no icon shows in both.
	{"key": "pins", "code": "PN", "title": "Pins", "group": "Custom",
		"anchor": "bottom", "texture": false, "size": 128, "custom": true, "slots": []},
]

## Rail section order. Every `FAMILIES[*].group` must appear here, or
## `_build_family_rail()` silently omits that family's rows.
const GROUP_ORDER: Array[String] = ["Ground textures", "Feature icons", "Structures", "Custom"]

## The inspector's preview-background choices, in canvas order. `mode` is
## `color` (flat fill) or `checker`; the hexes are the canvas's own swatch values
## (`Asset library window 1920`). They are literal colours, not theme tokens,
## because they are user-pickable art backdrops.
const PREVIEW_SWATCHES: Array[Dictionary] = [
	{"label": "white", "mode": "color", "color": Color(1, 1, 1)},
	{"label": "checker", "mode": "checker", "color": Color(1, 1, 1)},
	{"label": "dark", "mode": "color", "color": Color("#101218")},
	{"label": "green", "mode": "color", "color": Color("#3bbf5a")},
	{"label": "blue", "mode": "color", "color": Color("#3b6fe2")},
]

## The five places a slice can land, in `as_slice_apply`'s own `target` terms.
## The first four are the reference's own `#alSlTarget` options; `family` is
## `DCC_SHELL_SPEC.md` §8's "Assign to family" + "Fill from", which the
## reference expresses as a flat slot dropdown instead.
const SLICE_TARGETS: Array[Dictionary] = [
	{"key": "family", "label": "a family, slot by slot", "needs": ["family", "fill"]},
	{"key": "slot", "label": "the focused slot", "needs": []},
	{"key": "new_custom", "label": "one new custom icon", "needs": ["name", "set"]},
	{"key": "per_cell", "label": "separate custom icons (per cell)", "needs": ["set"]},
]

# ---------------------------------------------------------------------------
# Geometry, read off `Asset library window 1920`
# ---------------------------------------------------------------------------

## Family rail width in px, off the `Asset library window 1920` canvas.
const W_RAIL := 266
## Slot inspector width in px, off the canvas. Autowrap labels inside derive their minimum as this minus 52.
const W_INSPECTOR := 330
const H_BAR := 34          ## window bar
const H_BAND := 28         ## the three column header bands
## Status line height in px, off the canvas (doubled on a phone, where the line stacks).
const H_STATUS := 26
const H_TILE_ART := 76     ## default; the zoom slider drives it
## Gap between slot tiles in px, both axes, off the canvas.
const TILE_GAP := 12
## Slot-grid columns on the desktop composition, off the canvas.
const GRID_COLS := 6
const PHONE_GRID_COLS := 2   ## PH-12; see `_build_slot_grid()`.
## Slicer card width in px, off the canvas's 760 px card.
const W_SLICER := 760
## The canvas's card is 760 × ~390. This port's settings column carries three
## rows the canvas does not (the reference's own chroma key + tolerance, and
## the new-name / custom-set fields its flat target dropdown needs), so the
## card is taller by exactly those rows.
const H_SLICER := 560
## Slicer settings-column width in px, off the canvas; the summary label's wrap width is this minus 32.
const W_SLICER_SIDE := 274
## Sheet-preview band height in px (desktop): a labelled judgement sized to leave the settings column room.
const H_SHEET_PREVIEW := 296
## PH-12. Dp, on the same reasoning `city_viewer_window.gd`'s `PHONE_CANVAS_H`
## records: enough to read a sprite sheet's grid at the fit scale, and under a
## third of the screen so the settings column below opens on real controls.
const PHONE_SHEET_PREVIEW := 240
## Width of the label column of an inspector row (`_insp_row`), canvas value.
const W_INSP_LABEL := 70
## Edge of a square variant-strip tile in px, canvas value.
const SZ_VARIANT := 56
## Edge of a preview-background swatch in px, canvas value.
const SZ_SWATCH := 20

## The disclosure the family rail used to spend 90 px of prose on. Same words,
## now on the FAMILIES band's tooltip so the rail can look like the canvas.
## Backed by `cartalith-assets::slots`/`library` and `AssetDB::slots_in_family`;
## the eight-vs-24 count is recorded in `ASSET_LIBRARY_SCOPE.md` §1.
const FAMILIES_NOTE := "Nine families, including Sea marks, and the Pins category (the Custom set Pins). Capacity and fill counts shown here are live."

## **One string for both compositions, and it lists exactly what
## `_slot_matches()` looks at.** The two wells carried different placeholders
## and neither was true: the desktop one said `name · type · category · tag ·
## file` (the older `Cartalith DCC Shell.dc.html` canvas's own words, verbatim)
## and the phone one `name · type · tag · file`, while the filter read the slot
## name, the slot id and the grid code and nothing else. A search field that
## names four fields it does not read is the same defect class as a readout
## showing `0` for "no value": the user cannot tell a miss from an unsupported
## query. Tag and set are searchable for real as of 2026-09-06; `file` is not,
## and no longer claims to be -- `_slot_matches()` carries why.
##
## Hoisted to a constant so the desktop and phone wells cannot drift apart
## again, and so it sits one screen from the function that has to keep it true.
## MS-1 S4.5 (`window_represent.gd`, `S4_INVENTORY.md` section 18.8): the contract's shared helpers.
const WindowRepresent := preload("res://shell/window_represent.gd")
const SEARCH_PLACEHOLDER := "Search name · id · code · set · tag…"

## AS-07 closed 2026-08-23: `as_set_item_transform`/`as_reset_item_transform`
## exist now, so Scale/Pan/Fit/Reset below write straight through them.

## AS-12's holding area (DCC_SHELL_SPEC.md §8's rail: "plus Collections (tag
## sets, Unassigned imports with count)"): the reserved custom-slot `set` a
## slot-less import lands under, since `cartalith_assets::AssetDB` has no
## uid-less item concept for a real slot-less bucket to sit on.
const UNASSIGNED_SET := "Unassigned imports"

# ---------------------------------------------------------------------------
# Small drawn controls -- slot tile art, preview swatch, sheet-slicer preview
# ---------------------------------------------------------------------------

## A slot tile's art band, the inspector's preview, and the preview-background
## swatches are all the same drawing problem: a checkerboard ground (honest "no
## art data" rather than a guessed empty state) or a flat swatch, optionally
## with a baked thumbnail over it, plus the canvas's own corner marks. `_draw()`
## custom canvas, matching how `tool_overlay.gd`/`map_overlay.gd` already draw.
class SlotCell extends Control:
	var uid := ""
	var selected := false
	var bg_mode := "checker"   ## "checker" | "color"
	var bg_color := Color(1, 1, 1)
	var checker_px := 10.0     ## canvas: 10 px in a tile, 12 px in the preview
	## A real baked thumbnail (`as_thumbnail_png`) once one has loaded --
	## `null` means "no art data queried/found yet", still the checkerboard.
	var thumb: ImageTexture
	## Canvas marks: the word `empty` on an unfilled tile, a `×N` variant badge
	## bottom-right, a `☑` top-right while selected. `false`/0 draws none.
	var show_empty := false
	var variant_count := 0
	var show_check := false
	var draw_border := true
	## The canvas draws a *tile's* art on a flat ground (`#191c1e`) and the
	## *inspector preview's* art on the checkerboard, so straight alpha is
	## visible where it matters. One flag, because they are otherwise the same
	## control.
	var checker_under_art := false
	## Drag source (AS-12/AS-17 territory note: drag-and-drop onto slots).
	## Only the grid's own tiles set both -- the inspector preview and the
	## preview-background swatches reuse this same class for their drawing
	## and must not become drag sources by accident.
	var draggable := false
	var owner_window: AssetLibraryWindow

	## Takes mouse input so a tile receives clicks and drag starts. Swatches reuse
	## this class and need the clicks too; whether a given instance may be dragged is
	## `draggable`, never set here.
	func _ready() -> void:
		mouse_filter = Control.MOUSE_FILTER_STOP
		## A tile, swatch or variant cell is a `STOP` control that handles its own taps, which would swallow a touch
		## drag meant for the grid, rail or inspector scroller it sits in. This asks the shell for the shared touch
		## scroll (`DccWidgets.TAP_META`); the tap handlers use `DccWidgets.is_tap()` so a scroll selects nothing.
		set_meta(DccWidgets.TAP_META, true)
		## A long press lifts a draggable tile on touch (`DccWidgets.TouchScroll`, `LIFT_HOLD_SEC`); it asks this cell for
		## what to carry at the moment the hold completes, so the multi-selection is read then, not at build time.
		set_meta(DccWidgets.LIFT_META, _drag_payload)

	## Dragging a tile carries either the whole current multi-selection (if
	## this tile is part of one) or just itself -- `owner_window` decides
	## which, since only it knows `_selected`. Empty selection (an unfilled
	## slot with nothing to move) returns null, which Godot reads as "no drag
	## started" -- the standard way to refuse one from `_get_drag_data`.
	func _get_drag_data(_at_position: Vector2) -> Variant:
		## On a touch composition a drag starts only by a long press (`_lift_payload`, via `DccWidgets.LIFT_META`): the
		## engine's own drag begins after 10 px of travel, which is BEFORE the 8 dp scroll slop on a phone, so answering
		## it here would turn every swipe into a lift (owner, 2026-11-12: a quick swipe still scrolls).
		if DccTheme.is_touch():
			return null
		var payload := _drag_payload()
		if payload.is_empty():
			return null
		set_drag_preview(payload["preview"])
		return payload["data"]

	## The drag's data and its preview chip, `{"data", "preview"}`, or `{}` ("no value", never a made-up drag) when this
	## cell may not be dragged. The one builder behind both the pointer drag and the touch long-press lift.
	func _drag_payload() -> Dictionary:
		if not draggable or uid == "" or owner_window == null:
			return {}
		var uids: PackedStringArray = owner_window._drag_uids_for(uid)
		if uids.is_empty():
			return {}
		var preview := Label.new()
		preview.text = ("%s (%d)" % [uids[0], uids.size()]) if uids.size() > 1 else uids[0]
		preview.add_theme_color_override("font_color", DccTheme.c("text_bright"))
		## `panel` + a `border` hairline, not a bare `raised` fill. A drag preview
		## is a *floating* surface, and the prototype has none above `--pan`: it
		## raises the menu popup and the layers popover on `var(--pan)` with
		## `var(--bor)`, which is what this now is.
		##
		## The bare fill also had a light-theme hole. LIGHT `raised` is #fbfaf7,
		## byte-identical to LIGHT `panel`, so the preview was an invisible
		## rectangle over the library it was being dragged across -- and
		## `DccTheme.remap()`, which matches on exact RGBA walking the palette in
		## declaration order, resolves such a control through `panel` on a theme
		## flip and never hands `raised` back.
		##
		## The margins come with the border: `outline()` sets none, and the fill
		## this replaces needed none because there was no line for the text to sit
		## against. 8/3 is the popup item's own `padding:3px 14px`
		## (`03-menu-bar.md` §5) halved on the long axis, which is what a one-line
		## floating chip wants.
		var preview_box := DccTheme.outline("border", "panel")
		preview_box.content_margin_left = 8
		preview_box.content_margin_right = 8
		preview_box.content_margin_top = 3
		preview_box.content_margin_bottom = 3
		preview.add_theme_stylebox_override("normal", preview_box)
		return {"data": {"type": "asset_uids", "uids": uids}, "preview": preview}

	## Paints, in order: the ground (flat `sunken`/colour or the two-grey
	## checkerboard, per `bg_mode` and `checker_under_art`), the thumbnail, the
	## canvas's marks (`empty`, `xN` variants, the selection tick) and the border.
	## Pure drawing from this node's own fields; it must never query the engine.
	func _draw() -> void:
		var r := Rect2(Vector2.ZERO, size)
		## The "checker chosen, drawn flat" case -- `sunken`, so it is the same
		## grey as the checkerboard's own primary square below rather than a third
		## one. It was `raised`, which stopped being either checker grey in the
		## 2026-08-31 re-base; see that block's comment.
		if thumb != null and not (checker_under_art and bg_mode == "checker"):
			draw_rect(r, DccTheme.c("sunken") if bg_mode == "checker" else bg_color, true)
		elif bg_mode == "checker":
			## `sunken`/`panel` since 2026-09-03. This read `sunken`/`raised`,
			## under a comment saying *"not `sunken`/`panel_alt`: those two tokens
			## are one level apart and the checkerboard came out invisible"* --
			## true when written, and the 2026-08-31 token re-base then did the
			## same thing to the pair that comment recommended. `--ins` moved
			## #101112 -> #191c1e, from below `bg` to above `panel`, so on dark:
			##
			## |  | `sunken` | `raised` | delta |
			## |---|---|---|---|
			## | before | (16,17,18) | (23,25,26) | **(7,8,8)** |
			## | after  | (25,28,30) | (23,25,26) | **(2,3,4)** |
			##
			## `panel` #121314 (18,19,20) restores it at (7,9,10) -- the magnitude
			## the pair used to have -- and it is the prototype's own relationship
			## rather than a grey picked for being different: `--ins` is authored
			## as the inset that sits *on* `--pan`. Light was never affected
			## (#eceae4 against #fbfaf7 is (15,16,19)), which is why a light
			## capture would not have shown this.
			##
			## Do not reach for `raised` again to widen it. `DccTheme`'s own
			## `raised` comment records that the pair is no longer a ramp, and in
			## LIGHT `raised` is #fbfaf7 -- byte-identical to `panel` -- so
			## `remap()` resolves a `raised` control through `panel` on a theme
			## flip and never hands it back.
			var a := DccTheme.c("sunken")
			var b := DccTheme.c("panel")
			var yy := 0.0
			while yy < r.size.y:
				var xx := 0.0
				while xx < r.size.x:
					var idx := int(xx / checker_px) + int(yy / checker_px)
					draw_rect(Rect2(xx, yy,
						minf(checker_px, r.size.x - xx), minf(checker_px, r.size.y - yy)),
						a if idx % 2 == 0 else b, true)
					xx += checker_px
				yy += checker_px
		else:
			draw_rect(r, bg_color, true)
		if thumb != null:
			## Aspect-fit and centred, never stretched (fixed 2026-10-19, found
			## by AP-7): the thumbnail is a square family-canvas bake and the
			## cell is often not square, so filling `r` drew a disc as an
			## ellipse. The reference draws its square bake into a square
			## canvas (`ThumbnailRenderer.into`, v2.11 line 27422).
			var ts := thumb.get_size()
			var k := minf(r.size.x / maxf(ts.x, 1.0), r.size.y / maxf(ts.y, 1.0))
			var ds := ts * k
			draw_texture_rect(thumb, Rect2(r.position + (r.size - ds) * 0.5, ds), false)

		var font := DccTheme.mono(0)
		if show_empty and thumb == null:
			draw_string(font, Vector2(0.0, r.size.y * 0.5 + 3.0), "empty",
				HORIZONTAL_ALIGNMENT_CENTER, r.size.x, DccTheme.FS_MICRO,
				DccTheme.c("text_ghost"))
		if variant_count > 1:
			draw_string(font, Vector2(0.0, r.size.y - 5.0), "×%d" % variant_count,
				HORIZONTAL_ALIGNMENT_RIGHT, r.size.x - 4.0, DccTheme.FS_MICRO,
				DccTheme.c("accent"))
		if show_check and selected:
			draw_string(font, Vector2(0.0, 13.0), DccIcons.SYMBOLS["checked"],
				HORIZONTAL_ALIGNMENT_RIGHT, r.size.x - 4.0, DccTheme.FS_TINY,
				DccTheme.c("accent"))
		if draw_border:
			draw_rect(r, DccTheme.c("accent") if selected else DccTheme.c("line"), false, 1.0)

## A Collections-rail row (AS-12) -- a real drop target: dropping a
## `SlotCell`'s drag payload here adds every dragged uid to this collection
## (`as_batch_collect`). A dedicated `Button` subclass, the same reason
## `SlotCell` above is its own `class` rather than a bare node -- Godot's
## `_can_drop_data`/`_drop_data` are virtuals a script has to declare, and a
## plain `Button.new()` from `_rail_row`'s shared helper cannot carry them.
class CollectionRow extends Button:
	var owner_window: AssetLibraryWindow
	var coll_name := ""

	## Accepts only an `asset_uids` payload with at least one uid -- exactly what
	## `SlotCell._get_drag_data` produces -- so nothing else dragged across the rail
	## lights this row up as a target.
	func _can_drop_data(_at_position: Vector2, data: Variant) -> bool:
		return typeof(data) == TYPE_DICTIONARY and String(data.get("type", "")) == "asset_uids" \
			and not (data.get("uids", []) as Array).is_empty()

	## Hands the dropped uids to the window, which performs the real
	## `as_batch_collect`. No engine call here: this row is only the drop surface.
	func _drop_data(_at_position: Vector2, data: Variant) -> void:
		if owner_window != null:
			owner_window._on_drop_uids_on_collection(coll_name, data.get("uids", []))

## Phone only: the Collections rail lives in the FAMILIES pane, so a tile lifted in SLOTS had nowhere to land
## (OUTSTANDING_WORK "lifted Asset library tiles have no drop target in their own pane", 2026-11-23). This strip sits
## under the grid, hidden, and shows one `CollectionRow` per collection for exactly as long as an `asset_uids` drag is
## in flight. It polls the viewport per frame instead of listening for `NOTIFICATION_DRAG_BEGIN`: the long-press lift
## starts its drag through `Control.force_drag()`, which (measured 2026-11-23 on 4.7.2) sends no such notification.
## It must never take layout space outside a drag, and never offer a drop for any other payload (`CollectionRow.
## _can_drop_data` still filters).
class PhoneDropStrip extends HFlowContainer:
	var owner_window: AssetLibraryWindow
	var _shown := false

	## While a drag of asset ids is in flight, shows the strip (filling it once with one row per collection) and hides it
	## again when the drag ends. It does nothing for any other drag, and the strip takes no layout space outside a drag.
	func _process(_delta: float) -> void:
		var vp := get_viewport()
		var d: Variant = vp.gui_get_drag_data() if vp != null and vp.gui_is_dragging() else null
		var want: bool = typeof(d) == TYPE_DICTIONARY and String((d as Dictionary).get("type", "")) == "asset_uids"
		if want and not _shown:
			_shown = true
			owner_window._fill_phone_drop_strip(self)
			visible = get_child_count() > 0
		elif not want and _shown:
			_shown = false
			visible = false

## The slicer modal's sheet preview -- a real loaded `Image` plus the real cell
## rectangles the engine will cut, and (AS-17) real canvas interaction on top:
## wheel-zoom, middle-drag pan, click-to-select a cell, and a draggable handle
## on the grid's own Margin.
##
## The spans are **not** computed here. `computeCells`'s spacing is a
## half-gutter on interior edges only, so the outer cells come out wider than
## the interior ones, and the obvious equal-pitch formula this class used to
## carry drew a grid the slice did not actually follow. `as_slice_preview`
## hands back `col_x0`/`col_x1`/`row_y0`/`row_y1` in sheet pixels
## (`cartalith-assets::slicer::CellGrid::column_spans`), and this only maps
## them into view space -- the presentation half, which is all that belongs
## in GDScript. The canvas draws those spans dashed at 35% accent; that is a
## stroke change only, and does not touch the arithmetic above.
##
## **Which grid lines are draggable (AS-17).** The Margin handle sits on the grid
## rect's own top-left corner (`GridRect::inset`, a uniform inset of the sheet).
## Interior division lines are draggable as well, since
## `cartalith_assets::SliceGrid::with_lines`/`move_line` gave the engine real
## per-line positions: a handle at each interior line's midpoint, applied through
## `owner_window._on_slicer_line_dragged`. The first and last entry of each line
## array are the sheet edges and are never draggable.
##
## Click-to-select-a-cell narrows what Slice cuts: `_slice_opts()` hands the
## selected index to `as_slice_apply` as `only_cell`, and clicking the same cell
## again clears it back to the whole grid.
class SheetPreview extends Control:
	var img_tex: ImageTexture
	var col_x0: PackedFloat64Array = PackedFloat64Array()
	var col_x1: PackedFloat64Array = PackedFloat64Array()
	var row_y0: PackedFloat64Array = PackedFloat64Array()
	var row_y1: PackedFloat64Array = PackedFloat64Array()
	## AS-17: the *undisplaced* division lines (`as_slice_preview`'s
	## `col_lines_px`/`row_lines_px`) -- a drag handle's hit-test and draw
	## target, distinct from `col_x0`/`col_x1`'s gutter-narrowed cell edges.
	## `cols+1`/`rows+1` entries; indices `0` and the last are the outer sheet
	## edges (undraggable -- the grid rect's own margin owns those).
	var col_lines_px: PackedFloat64Array = PackedFloat64Array()
	var row_lines_px: PackedFloat64Array = PackedFloat64Array()
	## Cell indices the engine's detection pass found empty, so the overlay can
	## dim them the way §8's "19 non-empty" readout implies.
	var blank_cells: Dictionary = {}
	var usable := true
	var owner_window: AssetLibraryWindow

	## View transform: `zoom` multiplies the auto-fit scale, `pan` is an extra
	## pixel offset on top of the auto-centred position -- so `zoom=1,
	## pan=ZERO` reproduces the old fixed-fit behaviour exactly.
	var zoom := 1.0
	var pan := Vector2.ZERO
	var selected_cell := -1   ## flat row*cols+col index, -1 = none

	## Lowest sheet-preview zoom (a multiple of the auto-fit scale): a labelled judgement, a quarter of fit and no further.
	const MIN_ZOOM := 0.25
	## Highest sheet-preview zoom: a labelled judgement; 8x fit lets single pixels of a large sheet be inspected.
	const MAX_ZOOM := 8.0
	## Radius in px of the Margin and line drag handles; hit-tests add a 3 px grab slop. A labelled judgement for pointer-sized targets.
	const HANDLE_RADIUS := 6.0

	var _panning := false
	var _dragging_margin := false
	var _dragging_line_axis := ""   ## "col" / "row" / "" (not dragging a line)
	var _dragging_line_index := -1

	## Takes mouse input and click focus so wheel zoom, middle-drag pan and the
	## handle drags in `_gui_input` reach this control.
	func _ready() -> void:
		mouse_filter = Control.MOUSE_FILTER_STOP
		focus_mode = Control.FOCUS_CLICK

	## Back to fit-to-view (`zoom` 1, no `pan`); called when a new sheet loads and by the Reset view button.
	func reset_view() -> void:
		zoom = 1.0
		pan = Vector2.ZERO
		queue_redraw()

	## The same fit-then-zoom-then-pan transform `_draw()` uses, factored out
	## so input handling can convert between screen and sheet space without
	## duplicating (and risking drifting from) the drawing math.
	func _transform() -> Dictionary:
		var r := Rect2(Vector2.ZERO, size)
		if img_tex == null:
			return {"scale": 1.0, "origin": r.position}
		var tex_size := img_tex.get_size()
		if tex_size.x <= 0 or tex_size.y <= 0:
			return {"scale": 1.0, "origin": r.position}
		var fit_scale: float = minf(r.size.x / tex_size.x, r.size.y / tex_size.y)
		var scale: float = fit_scale * zoom
		var draw_size := tex_size * scale
		var origin := r.position + (r.size - draw_size) * 0.5 + pan
		return {"scale": scale, "origin": origin}

	## Maps a point in this control's space to sheet pixels, inverting `_transform()`. Must stay the exact inverse of `_sheet_to_screen`.
	func _screen_to_sheet(local_pos: Vector2) -> Vector2:
		var t := _transform()
		return (local_pos - (t["origin"] as Vector2)) / float(t["scale"])

	## Maps a sheet-pixel point to this control's space through `_transform()`; used for the handles and overlay.
	func _sheet_to_screen(sheet_pos: Vector2) -> Vector2:
		var t := _transform()
		return (t["origin"] as Vector2) + sheet_pos * float(t["scale"])

	## The Margin handle sits at the grid rect's own top-left corner in sheet
	## space -- `GridRect::inset`'s `(margin, margin)`. `-1` (no handle) before
	## a sheet is loaded.
	func _margin_handle_sheet_pos() -> Vector2:
		if owner_window == null:
			return Vector2(-1, -1)
		var m: float = owner_window._slicer_margin.value
		return Vector2(m, m)

	## Flat `row * cols + col` index of the cell containing `sheet_pos`, or -1.
	## Searches the engine's own spans (`col_x0`/`col_x1`, `row_y0`/`row_y1`),
	## half-open, so a click in a gutter between cells hits nothing rather than
	## snapping to a neighbour.
	func _find_cell(sheet_pos: Vector2) -> int:
		if col_x0.is_empty() or row_y0.is_empty():
			return -1
		var col := -1
		for i in col_x0.size():
			if sheet_pos.x >= col_x0[i] and sheet_pos.x < col_x1[i]:
				col = i
				break
		var row := -1
		for j in row_y0.size():
			if sheet_pos.y >= row_y0[j] and sheet_pos.y < row_y1[j]:
				row = j
				break
		if col < 0 or row < 0:
			return -1
		return row * col_x0.size() + col

	## AS-17: which interior line (if any) `local_pos` is close enough to
	## grab -- the outer two entries of `col_lines_px`/`row_lines_px` (indices
	## `0` and the last) are the sheet edges, not draggable lines, so they are
	## excluded from the start rather than relying on `move_line`'s own
	## no-op refusal to keep the click from being swallowed for nothing.
	func _find_line(local_pos: Vector2) -> Dictionary:
		var t := _transform()
		var origin: Vector2 = t["origin"]
		var scale: float = t["scale"]
		var tex_size: Vector2 = img_tex.get_size() if img_tex != null else Vector2.ZERO
		var draw_size := tex_size * scale
		var reach := HANDLE_RADIUS + 3.0
		if col_lines_px.size() > 2 and local_pos.y >= origin.y - reach and local_pos.y <= origin.y + draw_size.y + reach:
			for i in range(1, col_lines_px.size() - 1):
				var sx := origin.x + float(col_lines_px[i]) * scale
				if absf(local_pos.x - sx) <= reach:
					return {"axis": "col", "index": i}
		if row_lines_px.size() > 2 and local_pos.x >= origin.x - reach and local_pos.x <= origin.x + draw_size.x + reach:
			for j in range(1, row_lines_px.size() - 1):
				var sy := origin.y + float(row_lines_px[j]) * scale
				if absf(local_pos.y - sy) <= reach:
					return {"axis": "row", "index": j}
		return {}

	## Sheet-preview input. Wheel zooms about the cursor (1.2x per notch);
	## middle-drag pans; left press picks, in priority order, the Margin handle, an
	## interior line handle, then a cell (re-clicking the selected cell clears it);
	## left release ends any drag. Motion applies the active drag: pan, margin (clamped
	## to just under half the shorter side so the grid cannot invert) or a line
	## (converted and clamped by the window and the engine's `move_line`). Does nothing
	## until a sheet is loaded; every handled event calls `accept_event()`.
	func _gui_input(event: InputEvent) -> void:
		if img_tex == null:
			return
		if event is InputEventMouseButton:
			var mb := event as InputEventMouseButton
			if mb.button_index == MOUSE_BUTTON_WHEEL_UP and mb.pressed:
				_zoom_at(mb.position, 1.2)
				accept_event()
			elif mb.button_index == MOUSE_BUTTON_WHEEL_DOWN and mb.pressed:
				_zoom_at(mb.position, 1.0 / 1.2)
				accept_event()
			elif mb.button_index == MOUSE_BUTTON_MIDDLE:
				_panning = mb.pressed
				accept_event()
			elif mb.button_index == MOUSE_BUTTON_LEFT:
				if mb.pressed:
					var handle_screen := _sheet_to_screen(_margin_handle_sheet_pos())
					var line_hit := _find_line(mb.position)
					if handle_screen.distance_to(mb.position) <= HANDLE_RADIUS + 3.0:
						_dragging_margin = true
					elif not line_hit.is_empty():
						_dragging_line_axis = String(line_hit["axis"])
						_dragging_line_index = int(line_hit["index"])
					else:
						var idx := _find_cell(_screen_to_sheet(mb.position))
						## AS-17: clicking the already-selected cell again
						## clears it -- click-to-toggle deselect, since there
						## is no separate "clear selection" control here.
						selected_cell = -1 if idx == selected_cell and idx >= 0 else idx
						queue_redraw()
						if owner_window != null:
							owner_window._on_slicer_cell_selected(selected_cell)
				else:
					_dragging_margin = false
					_dragging_line_axis = ""
					_dragging_line_index = -1
				accept_event()
		elif event is InputEventMouseMotion:
			var mm := event as InputEventMouseMotion
			if _panning:
				pan += mm.relative
				queue_redraw()
				accept_event()
			elif _dragging_margin and owner_window != null:
				var sp := _screen_to_sheet(mm.position)
				var tex_size := img_tex.get_size()
				var cap: float = maxf(0.0, minf(tex_size.x, tex_size.y) * 0.5 - 1.0)
				var new_margin: float = clampf(minf(sp.x, sp.y), 0.0, cap)
				owner_window._on_slicer_margin_dragged(new_margin)
				accept_event()
			elif _dragging_line_axis != "" and owner_window != null:
				var sp := _screen_to_sheet(mm.position)
				var value: float = sp.x if _dragging_line_axis == "col" else sp.y
				owner_window._on_slicer_line_dragged(_dragging_line_axis, _dragging_line_index, value)
				accept_event()

	## Zooms by `factor` (clamped to `MIN_ZOOM`..`MAX_ZOOM`) while keeping the sheet
	## point under `local_pos` fixed on screen, by re-deriving `pan` from the new
	## scale. Requires `img_tex` to be set; `_gui_input` guarantees it.
	func _zoom_at(local_pos: Vector2, factor: float) -> void:
		var before := _screen_to_sheet(local_pos)
		zoom = clampf(zoom * factor, MIN_ZOOM, MAX_ZOOM)
		var t := _transform()
		var after_origin: Vector2 = local_pos - before * float(t["scale"])
		var r := Rect2(Vector2.ZERO, size)
		var tex_size: Vector2 = img_tex.get_size()
		var fit_scale: float = minf(r.size.x / tex_size.x, r.size.y / tex_size.y)
		var draw_size := tex_size * fit_scale * zoom
		pan = after_origin - r.position - (r.size - draw_size) * 0.5
		queue_redraw()

	## Draws the ground and frame, the sheet, then (only when the engine says the grid
	## is `usable`) per-cell overlays: a dim wash on empty cells, an accent frame on the
	## selected one and dashed right/bottom edges at 35% accent (a stroke change only;
	## spans come from the engine). Last come the Margin handle and the interior-line
	## handles. Must never compute cell geometry itself.
	func _draw() -> void:
		var r := Rect2(Vector2.ZERO, size)
		draw_rect(r, DccTheme.c("sunken"), true)
		draw_rect(r, DccTheme.c("line"), false, 1.0)
		if img_tex == null:
			return
		var tex_size := img_tex.get_size()
		if tex_size.x <= 0 or tex_size.y <= 0:
			return
		var t := _transform()
		var scale: float = t["scale"]
		var origin: Vector2 = t["origin"]
		var draw_size := tex_size * scale
		draw_texture_rect(img_tex, Rect2(origin, draw_size), false)
		if not usable or col_x0.is_empty() or row_y0.is_empty():
			return
		var line_color := DccTheme.c("accent")
		line_color.a = 0.35
		var cols := col_x0.size()
		for j in row_y0.size():
			for i in cols:
				var cell := Rect2(
					origin.x + float(col_x0[i]) * scale,
					origin.y + float(row_y0[j]) * scale,
					float(col_x1[i] - col_x0[i]) * scale,
					float(row_y1[j] - row_y0[j]) * scale)
				if blank_cells.has(j * cols + i):
					draw_rect(cell, Color(0, 0, 0, 0.45), true)
				if j * cols + i == selected_cell:
					draw_rect(cell, DccTheme.c("accent"), false, 2.0)
				draw_dashed_line(cell.position + Vector2(cell.size.x, 0.0),
					cell.position + cell.size, line_color, 1.0, 4.0)
				draw_dashed_line(cell.position + Vector2(0.0, cell.size.y),
					cell.position + cell.size, line_color, 1.0, 4.0)
		## The Margin handle -- a filled dot so it reads as grabbable, distinct
		## from the dashed cell lines it sits among.
		var handle_pos := _sheet_to_screen(_margin_handle_sheet_pos())
		draw_circle(handle_pos, HANDLE_RADIUS, DccTheme.c("accent") if _dragging_margin else DccTheme.c("text_bright"))
		draw_circle(handle_pos, HANDLE_RADIUS, DccTheme.c("bg"), false, 1.5)
		## AS-17's interior-line handles: a small diamond at the line's
		## midpoint (col lines) or midpoint (row lines), same grabbable-dot
		## language as the Margin handle so both read as "drag me" rather than
		## one looking real and the other looking decorative.
		if col_lines_px.size() > 2:
			var mid_y := origin.y + draw_size.y * 0.5
			for i in range(1, col_lines_px.size() - 1):
				var hp := Vector2(origin.x + float(col_lines_px[i]) * scale, mid_y)
				var on: bool = _dragging_line_axis == "col" and _dragging_line_index == i
				draw_circle(hp, HANDLE_RADIUS * 0.7, DccTheme.c("accent") if on else DccTheme.c("text_faint"))
				draw_circle(hp, HANDLE_RADIUS * 0.7, DccTheme.c("bg"), false, 1.0)
		if row_lines_px.size() > 2:
			var mid_x := origin.x + draw_size.x * 0.5
			for j in range(1, row_lines_px.size() - 1):
				var hp2 := Vector2(mid_x, origin.y + float(row_lines_px[j]) * scale)
				var on2: bool = _dragging_line_axis == "row" and _dragging_line_index == j
				draw_circle(hp2, HANDLE_RADIUS * 0.7, DccTheme.c("accent") if on2 else DccTheme.c("text_faint"))
				draw_circle(hp2, HANDLE_RADIUS * 0.7, DccTheme.c("bg"), false, 1.0)

# ---------------------------------------------------------------------------
# State
# ---------------------------------------------------------------------------

## The `DccApp` that opened this window; supplies phone fitting (`phone_fit`) and app-
## level actions. Set by `setup()`; never used before it.
var _host: DccApp
## The engine bridge every `as_*` asset-library call goes through; also the source of the
## `world_loaded` refresh signal. Set by `setup()`.
var _bridge: EngineBridge

## Key of the family whose slots the grid shows; `""` means none chosen (the grid shows
## the empty state or a collection/Unassigned view instead).
var _current_family := ""
## The header search box's text, applied by `_refresh_grid()` as a filter over the
## current slot list.
var _search_text := ""
## MS-1 S4.5 batch 5: the search box (the phone's and the desktop's are one field here; a local variable before), so the
## re-present path can write what was typed. `represent_capture()` reads `_search_text`, which the box's own signal keeps.
var _search_edit: LineEdit
## MS-1 S4.5 batch 5: the grid's zoom slider (a local before), for the same reason.
var _zoom_slider: HSlider
var _sort_mode := 0          ## 0 = slot order, 1 = name
## Thumbnail edge in pixels, driven by the zoom control; starts at the desktop tile size
## `H_TILE_ART` and is set to 120 on a phone in `setup()`.
var _cell_px := float(H_TILE_ART)
## Desktop header parts `_fit_to_width()` adapts (null on a phone).
var _hdr_row: HBoxContainer
## The desktop header search `LineEdit`; kept so `_fit_to_width()` can tell it apart from
## the chips it hides when narrow. Null on a phone.
var _hdr_search: LineEdit
## The desktop header subtitle label; `_fit_to_width()` hides it when the header is too
## narrow and shows it again otherwise. Null on a phone.
var _hdr_sub: Label
## True while batch selection (Tag/Collect/Rename/Duplicate/Delete) is on; toggled by
## `_toggle_select_mode()`.
var _select_mode := false
var _selected: Dictionary = {}     ## uid -> true
## Grid index of the last plain-clicked cell, the anchor for shift-click range selection
## (`mini`/`maxi` span); `-1` when there is none. Reset when the grid is rebuilt.
var _last_index := -1
## Uid of the slot shown in the inspector; `""` means no slot focused.
var _focused_uid := ""
var _preview_index := 0            ## which variant the inspector preview shows (AS-14)
var _slot_order: Array = []        ## current family's filtered/sorted entries
var _cells: Dictionary = {}        ## uid -> {"tile": PanelContainer, "cell": SlotCell}
## Inspector preview background mode (`"checker"` or one of the swatch modes in
## `PREVIEW_SWATCHES`).
var _preview_bg := "checker"
## Colour used when `_preview_bg` is a swatch with a solid colour; set together with
## `_preview_bg` from the clicked `PREVIEW_SWATCHES` entry.
var _preview_color := Color(1, 1, 1)
## Set by every mutating call, cleared by Apply to map -- the status line's own
## `● library edited — apply to map to use it`.
var _dirty := false

## Header sort `OptionButton`: "Sort: slot order" (0) / "Sort: name" (1), mirrored in
## `_sort_mode`.
var _sort_button: OptionButton
## Header chip that toggles `_select_mode`; its glyph is rewritten by the select-mode
## refresh.
var _select_mode_btn: Button
var _rail_buttons: Dictionary = {}   ## family key -> {button, code, name, count}
## The families rail header's count readout (`FAMILIES.size()`); its tooltip is
## `FAMILIES_NOTE`.
var _rail_count_label: Label
## AS-12's Collections rail: non-empty means the grid is showing a
## collection's members instead of a family's slots (`_refresh_grid_collection`).
var _current_collection := ""
var _collection_buttons: Dictionary = {}   ## collection name -> {button, name, count}
## Container the dynamic collection rows are rebuilt into, below the pinned Unassigned
## row.
var _collections_rail_body: VBoxContainer
var _delete_collection_btn: Button   ## `PARITY_AUDIT.md` §23 F13 -- as_drop_collection.
## AS-12's "Unassigned imports" holding bucket: a pinned row above the
## dynamic collections list (`_build_unassigned_row`), backed by ordinary
## custom slots under the reserved `UNASSIGNED_SET` name -- see
## `as_add_custom_slot`'s own doc comment, which names this bucket as the
## real engine call it would sit on top of.
var _current_unassigned := false
var _unassigned_row: Dictionary = {}   ## {button, name, count}
## AP-9 (`ASSET_PACK_TOOLS_PROPOSAL.md` gap 15): the rail's two pinned lists,
## Favourites and Recent, stored per install in `DccSettings`
## (`asset_favourites` / `asset_recent`). `_current_pinned` is "favourites",
## "recent", or "" when neither is the rail's selection; `_pinned_rows` maps
## each key to its {button, name, count}.
var _current_pinned := ""
var _pinned_rows: Dictionary = {}
## AP-9: the inspector head's star, which adds or removes the focused slot
## from Favourites.
var _insp_star: Button
## The slot grid; columns come from `GRID_COLS` or `PHONE_GRID_COLS`. Children are
## rebuilt by every `_refresh_grid*()`.
var _grid: GridContainer
## The label above the grid naming what it currently shows (a family, a collection, or
## `UNASSIGNED IMPORTS`).
var _grid_header: Label
## The `N SELECTED` readout beside the grid header; meaningful only in select mode.
var _select_count_label: Label

## Real per-slot state from the last `as_family_slots(family_key)` call --
## uid -> {"item_count","filled","has_dupe"} -- rebuilt on every `_refresh_grid()`.
var _slot_state: Dictionary = {}
## Header chip: Apply to map (clears `_dirty`).
var _apply_btn: Button
## Header chip: export the pack as a .zip.
var _export_btn: Button
## Rail-footer chip: Import image….
var _import_btn: Button
## Footer chip: Validate the pack.
var _validate_btn: Button
## Footer chip: Clear library… (destructive; confirmation is in `_on_clear_library()`).
var _clear_btn: Button
var _batch_buttons: Dictionary = {}   ## "tag"/"collect"/"rename"/"duplicate"/"delete" -> Button
## Ruling FP: the grid band's "Add pin…" (visible only in the Pins category) and the inspector's Pin section (name, colour,
## Apply; visible only for a slot of the Pins set).
var _add_pin_btn: Button
var _insp_pin_box: VBoxContainer
var _insp_pin_name: LineEdit
var _insp_pin_color: ColorPickerButton
var _insp_pin_apply: Button
## Pack-metadata `name` field. Rewritten by `_refresh_pack_status()` only when it does
## not have focus, so typing is never clobbered.
var _pack_name_field: LineEdit
## Pack-metadata `author` field (same focus rule as `_pack_name_field`).
var _pack_author_field: LineEdit
## Pack-metadata `license` field (same focus rule as `_pack_name_field`).
var _pack_license_field: LineEdit

## The inspector is built once and refreshed in place -- rebuilding it on every
## selection is what used to clobber the pack-metadata fields mid-typing.
var _insp_head: Label
## Inspector placeholder ("Select a slot to inspect it."), shown when `_focused_uid` is
## empty.
var _insp_empty: Label
## Inspector body, hidden while `_insp_empty` shows.
var _insp_detail: VBoxContainer
## Large preview cell of the focused slot's current variant.
var _insp_preview: SlotCell
## Mono label with the focused item's file name (clipped).
var _insp_file: Label
## Slot-transform scale slider, in percent (the readout divides by 100 to the engine's
## scale).
var _insp_scale: HSlider
## Text readout of `_insp_scale` as a percentage; `—` when nothing is focused.
var _insp_scale_readout: Label
## Slot-transform pan X spin box.
var _insp_pan_x: SpinBox
## Slot-transform pan Y spin box.
var _insp_pan_y: SpinBox
## Inspector `Fit` chip: reset the transform, then re-fit to the slot's anchor.
var _insp_fit_btn: Button
## Inspector `Reset` chip: scale 1.00x, pan (0, 0).
var _insp_reset_btn: Button
var _insp_syncing := false   ## true while _refresh_inspector writes the controls above
## Inspector `Replace…` chip; disabled when the slot has no item to replace.
var _insp_replace_btn: Button
## Inspector `Move to…` chip and its menu (2026-11-17): moves the previewed variant into another slot of its kind
## (`as_move_item`). The only way to give a `Ground candidates` tile the ground slot it was meant for.
var _insp_move_btn: Button
## The `Move to…` picker (2026-11-17): a themed, grouped, searchable list in a `PopupPanel`, replacing the stock
## `PopupMenu` (unthemed Godot, and 35 rows tall on a phone). Built on the first press by `_build_move_sheet`.
var _move_sheet: PopupPanel
var _move_search: LineEdit
var _move_list: VBoxContainer
var _move_scroll: ScrollContainer
var _move_empty: Label
## One entry per `_move_targets` row, index-parallel: `{btn, label}`. Group headers are in `_move_heads`.
var _move_rows: Array = []
var _move_heads: Array = []
## The tallest the picker may be, as a fraction of the view's height (its list scrolls inside). Labelled judgement: tall enough
## to show a dozen 44 dp rows on a phone, short enough to leave the inspector's chip row visible above a desktop popover.
const MOVE_SHEET_MAX_FRAC := 0.62
## The `[{uid, label}]` rows the open menu was built from (`as_move_targets`), index-parallel to its items.
var _move_targets: Array = []
## Inspector `Variant` chip: import another image into the slot (AS-14).
var _insp_variant_btn: Button
var _insp_swatches: Array = []        ## SlotCell, parallel to PREVIEW_SWATCHES
## Anchor-choice chips keyed by anchor key; `_refresh_inspector` sets the one matching
## the slot's anchor.
var _insp_anchor_chips: Dictionary = {}
## Flow container holding the focused slot's tag chips.
var _insp_tags: HFlowContainer
## The `VARIANTS` header; its tooltip explains that the strip chooses the preview, not
## render-time weights (AS-14).
var _insp_variants_head: Label
## Strip of variant thumbnails; clicking one sets `_preview_index`.
var _insp_variants: HBoxContainer
## Wrapped explanatory note at the foot of the inspector.
var _insp_note: Label
## AP-4/AP-7: the inspector's REFINE section (`ASSET_PACK_TOOLS_PROPOSAL.md`
## §4, "under Tags"). Shown for every family since AP-7: the seam rows only
## for the tiled ground families (`_insp_seam_box`), the verb chips for all,
## each disabled with its reason where it does not apply.
var _insp_refine: Control
## AP-4's seam readout and Make seamless row; ground textures only.
var _insp_seam_box: Control
## The seam readout for the previewed variant (`as_seam_check`): the wrap and
## centre-line differences and the verdict, or the reason there are none.
var _insp_seam_label: Label
## `Make seamless`: writes a NEW variant (Ruling CQ Q7); disabled unless the
## previewed variant is a seam by AP-2's measure, since a tile that already
## wraps is left untouched anyway.
var _insp_seam_btn: Button
## AP-10's line-art block (`shell/lineart_refine.gd`), sprite families only.
var _lineart = null
## AP-7's verb chips, keyed `fit_all`, `trim`, `pad`, `flip`, `tint`,
## `outline`, `shadow`, `harmonise` (`REFINE_VERBS`).
var _refine_btns: Dictionary = {}
## What the last REFINE action did, in words (its `note`), or empty.
var _insp_refine_note: Label
## The slot `_insp_refine_note` speaks about; the note is hidden when the
## inspector moves to another slot, so it never describes the wrong art.
var _refine_note_uid := ""
## `Undo` for the last REFINE action (Make seamless, a verb, or Fit all).
## Shown only while `_refine_undo` still describes something to undo.
var _insp_refine_undo_btn: Button
## The last REFINE action's undo record, or `{}`:
## `{kind: "variant", uid, index, hash, what}` for a verb or Make seamless
## (Undo removes that variant, only while its content hash still matches), or
## `{kind: "fit", rows: [{uid, index, hash, scale, pan_x, pan_y}], what}` for
## Fit all (Undo puts each OLD transform back, only where the item is still
## the same image). A variant record is dropped by `_refresh_refine` when its
## slot no longer has that index.
var _refine_undo: Dictionary = {}
## AP-7's verbs in the order the REFINE section draws them: key, chip text,
## tooltip. The key is what `as_refine` takes (`fit_all` goes to `as_fit_all`).
## Every tooltip says the original stays as it was, because that is the
## promise (Ruling CQ Q7) a user most needs before pressing one.
const REFINE_VERBS := [
	["fit_all", "Fit all", "Give every variant of the selected slots (or, with nothing selected, of this slot) the Fit placement. Placement only: no pixel changes and no variant is added; Undo puts the old placements back."],
	["trim", "Trim", "Crop away the transparent margin, as a new variant. The original stays as it was."],
	["pad", "Pad", "Add a transparent margin a tenth of the longer side on every side, as a new variant. The original stays as it was."],
	["flip", "Flip", "Mirror left to right, as a new variant. The original stays as it was."],
	["tint", "Tint", "A small random change of hue, saturation and value, as a new variant; each press makes a different one. The original stays as it was."],
	["outline", "Outline", "Draw a dark outline behind the art at the 256² size the pack ships, as a new variant. The original stays as it was."],
	["shadow", "Shadow", "Draw a soft drop shadow below-right of the art at the 256² size the pack ships, as a new variant. The original stays as it was."],
	["harmonise", "Harmonise", "Turn the art's hue to the nearest colour of the current Look's palette, and its saturation halfway there, as a new variant. Value and transparency are untouched. The original stays as it was."],
]

## Status-line readout: `library edited — apply to map to use it` while `_dirty`, else
## `in sync with the map`.
var _status_state: Label
## Status-line readout of the active pack: name, filled/total slots, item count.
var _status_pack: Label

## The Sprite sheet slicer dialog (a child `Window` of this one); built by
## `_build_slicer_modal()` from `setup()`.
var _slicer: AcceptDialog
## The sheet image the slicer is working on; null until a sheet is chosen and again after
## it is cleared.
var _sheet_image: Image
var _sheet_loaded := false          ## the engine holds a decoded sheet (`as_load_sheet`)
## The `SheetPreview` control that draws the sheet and the draggable grid lines.
var _sheet_preview: SheetPreview
## Mono label with the chosen sheet's name and size ("no sheet chosen" initially).
var _sheet_readout: Label
## Button resetting the preview's pan/zoom.
var _slicer_reset_view_btn: Button
## Slicer Columns spin box (1..128 per its builder); changing it clears the custom column
## lines.
var _slicer_cols: SpinBox
## Slicer Rows spin box; changing it clears the custom row lines.
var _slicer_rows: SpinBox
## Slicer Margin spin box (pixels, 0..512 per its builder).
var _slicer_margin: SpinBox
## Slicer Spacing spin box (pixels, 0..256 per its builder).
var _slicer_spacing: SpinBox
## Wrapped readout of how many cells will be added, recomputed by
## `_refresh_slicer_summary()`.
var _slicer_summary: Label
## The Slice action button.
var _slice_btn: Button
## Check button for `Trim transparent edges`; state mirrored in `_slice_trim`.
var _slicer_trim: Button
## Check button for `Skip empty cells`; state mirrored in `_slice_skip_empty`.
var _slicer_skip: Button
## Check button for `Background → transparent`; state mirrored in `_slice_chroma`.
var _slicer_chroma: Button
## Colour picker for the key colour of the chroma step (alpha editing off).
var _slicer_chroma_color: ColorPickerButton
## Chroma tolerance spin box (0..150 per its builder; the unit is the engine's colour
## distance, source not restated here).
var _slicer_chroma_tol: SpinBox
## Where the slices go (an entry of `SLICE_TARGETS`); index mirrored in
## `_slice_target_index`.
var _slicer_target: OptionButton
## Family choice for slices that need one; index mirrored in `_slice_family_index`.
var _slicer_family: OptionButton
## The two fill-mode segments, keyed `first` (first empty slot) and `over` (overwrite);
## see `_set_fill()`.
var _slicer_fill_chips: Dictionary = {}
## Slicer name field for the items created.
var _slicer_name: LineEdit
## Slicer set-name field (default text `Default`).
var _slicer_set: LineEdit
## AS-17: `cartalith_assets::SliceGrid::col_lines`/`row_lines` overrides, in
## the engine's own fraction units -- empty means "uniform, no override" (the
## reference's own always-uniform grid), matching `as_slicer_move_line`'s and
## `_slice_opts()`'s own empty-means-None convention.
var _slicer_col_lines: PackedFloat64Array = PackedFloat64Array()
## Custom row-line positions, same convention as `_slicer_col_lines`.
var _slicer_row_lines: PackedFloat64Array = PackedFloat64Array()

## Option state behind `_slicer_trim`, sent as `trim` in the slice options.
var _slice_trim := false
## Option state behind `_slicer_skip` (default true), sent as `skip_empty`.
var _slice_skip_empty := true
## Option state behind `_slicer_chroma`, sent as `chroma`.
var _slice_chroma := false
## Index into `SLICE_TARGETS` of the chosen target.
var _slice_target_index := 0
## Index into `FAMILIES` of the chosen slicer family.
var _slice_family_index := 0
## Fill mode behind `_slicer_fill_chips`: true = overwrite, false = fill first empty;
## sent as `overwrite`.
var _slice_overwrite := false

# ---------------------------------------------------------------------------
# Phone (§13) -- PH-12
# ---------------------------------------------------------------------------
#
# This window is the one the owner named on the OnePlus 12 device pass
# (2026-08-25): *"not all screens are optimised for a mobile phone, among
# others the asset manager screen."* It had none of the shell's three-call
# phone treatment (`DccWidgets.phone_window` / `phone_present` /
# `DccShell.phone_fit`), so `_popup_full()` filled a 1440x3168 panel with a
# composition authored at 1180x760 and drew every one of it at **native device
# resolution**. Measured before the fix, at 1440x3168 (`_ph9_probe.gd`):
# 59 tappable controls, all 59 under §13's floor (44 dp = 161 physical px at
# this density), the smallest **13 px** -- about 0.65 mm on a 510 ppi panel.
#
# The content scale fixes the density. What it cannot fix is the composition:
# the canvas's three columns are a 266 px rail, a flexible grid and a 330 px
# inspector, and 266 + 330 = 596 of the 393 dp a phone has before the grid gets
# a single pixel. `phone_window()` returns `is_phone` precisely so a caller can
# answer that, and this window answers it the way §13 answers it for the docks
# -- *"docks become full-height sheets, one at a time"*. The three columns
# become three full-width panes behind a segmented switcher, and the switcher
# follows the work rather than waiting to be pressed: picking a family moves to
# SLOTS, focusing a slot moves to SLOT. A slot-less import that lands in
# Unassigned imports does both, in that order, which is what it does on the
# desktop composition too -- there all three panes are simply visible at once.
#
# The window bar is the other thing that does not survive 393 dp: a 340 px
# search well plus six chips is ~880 px of minimum width, and a `BoxContainer`
# handed more minimum than it has does not clip, it **overlaps**
# (`open_project_dialog.gd`'s own finding). Phone splits it into a full-width
# search row over an `HFlowContainer` of chips, which wraps instead.
## Phone: the drop strip under the SLOTS grid (`PhoneDropStrip`); null on a pointer composition.
var _phone_drop_strip: Control
var _phone := false
var _phone_pane := ""                  ## "families" | "slots" | "slot"
## Segmented-switcher buttons keyed by pane (`families` / `slots` / `slot`); phone only.
var _phone_pane_buttons: Dictionary = {}
## Phone pane holding the families rail.
var _phone_rail: Control
## Phone pane holding the slot grid.
var _phone_grid: Control
## Phone pane holding the inspector.
var _phone_inspector: Control
## The phone window's title label; its trail text names the current pane.
var _phone_title: Label
## True when the slicer dialog got the phone treatment (`DccWidgets.phone_window`),
## switching its body to a vertical layout.
var _slicer_phone := false

# ---------------------------------------------------------------------------
# The canvas's control vocabulary
#
# The `Asset library window 1920` screen draws exactly four kinds of control,
# and none of them is a stock Godot widget: an outline **chip** (`padding:4px
# 9px; border:1px solid`), a smaller outline **segment** (`3px 8px`, used for
# anchor/fill-from), an outline **well** (a bordered text field), and a plain
# **text button** (the grid header's batch verbs, which carry no border at all).
#
# They were written here, with the note *"if a second window needs them, they
# move."* The 2026-08-20 Data manager rebuild is that second window, so the
# bodies now live in `dcc_widgets.gd` alongside the dock vocabulary. These
# eight stay as one-line delegators so none of this file's many call sites moved
# with them -- a rename across a file this size is churn that would have
# obscured the diff of a rebuild happening in the very next commit.
# ---------------------------------------------------------------------------

## One-line delegator to `DccWidgets.box` (outline box from theme tokens); kept so this file's call sites did not move.
static func _box(border_token: String, bg_token: String, px: int, py: int) -> StyleBoxFlat:
	return DccWidgets.box(border_token, bg_token, px, py)

## One-line delegator to `DccWidgets.chip` (the canvas's outline chip button).
static func _chip(parent: Control, text: String, on_press: Callable,
		accent: bool = false, px: int = 9, py: int = 4) -> Button:
	return DccWidgets.chip(parent, text, on_press, accent, px, py)

## One-line delegator to `DccWidgets.segment` (the smaller outline segment button).
static func _segment(parent: Control, text: String, on_press: Callable) -> Button:
	return DccWidgets.segment(parent, text, on_press)

## One-line delegator to `DccWidgets.set_segment_on`: lights or dims a segment.
static func _set_segment_on(b: Button, on: bool) -> void:
	DccWidgets.set_segment_on(b, on)

## One-line delegator to `DccWidgets.well`: restyles a text field as the canvas's bordered well.
static func _well(le: Control, px: int = 9, py: int = 4, accent: bool = false) -> void:
	DccWidgets.well(le, px, py, accent)

## Delegator to `DccWidgets.text_button` (borderless text verb), with the
## phone tap floor re-stated in THIS window's units.
##
## The factory floors its button at `PHONE_TAP_MIN * phone_scale()`, right
## for a control in the unscaled shell. This window and its slicer are
## content-scaled by `phone_scale()` on a phone (`phone_present()`, see
## `_init`'s `phone_fit(self, 1.0)` note), so that floor was applied twice:
## the SLOTS pane's batch verbs (Tag, Collect, Rename, Duplicate, Delete)
## drew about 115 dp square at 1080 x 2340 (filed with AP-9, 2026-10-19;
## the inspector star's identical case is noted at `_insp_star`). Here the
## floor is the bare 44 on both axes, which the content scale turns into
## 44 dp, the same figure the window's own `phone_fit(…, 1.0)` pass gives
## every other button. Desktop and tablet: the factory sets no floor and
## nothing here runs. Must never re-apply `phone_scale()`.
static func _text_button(parent: Control, text: String, on_press: Callable) -> Button:
	var b := DccWidgets.text_button(parent, text, on_press)
	if DccTheme.is_phone():
		b.custom_minimum_size = Vector2(DccTheme.PHONE_TAP_MIN, DccTheme.PHONE_TAP_MIN)
	return b

## One-line delegator to `DccWidgets.band`, fixing the band height to `H_BAND`.
static func _band(parent: Control, pad_x: int, gap: int = 14) -> HBoxContainer:
	return DccWidgets.band(parent, pad_x, gap, H_BAND)

## A 1 px horizontal `line_soft` hairline, expanding to the parent's width; separates tile art from caption and inspector sections.
static func _rule_soft() -> Control:
	var r := ColorRect.new()
	r.color = DccTheme.c("line_soft")
	r.custom_minimum_size = Vector2(0, 1)
	r.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	return r

## **Re-anchored 2026-09-07, and the figure it used to quote is wrong.**
##
## This comment read *"§11: no fills, radius 0, a 2 px rule with the travelled
## part in accent"*. §11 is the superseded radius rule the owner retired on
## 2026-09-07 (*"the radius should follow the newest designs"*), so the
## citation was re-measured against the live set before being re-pointed --
## and the newest designs do not draw this control the way either the old
## citation or the code below says.
##
## **Measured in `design/mcp-2026-09-07/`.** Every slider track in both
## desktop-class canvases is one string, and there is no second variant:
##
##   <span onPointerDown=… style="…;height:var(--ctl);…;touch-action:none">
##     <span style="flex:1;height:4px;border-radius:2px;background:var(--ins)">
##       <span style="…;border-radius:2px;background:var(--acc);width:…%">
##
## `Cartalith DCC Environment.dc.html` **21** of them, `Cartalith Tablet.dc.html`
## **11**, and each file's only other `height:2px` is not a slider. So the
## canvas says **4 px tall, radius 2, ground `--ins` (= `sunken`), travelled
## part `--acc` at the same radius** -- at *both* densities.
##
## **What the code draws instead, and why it is left alone.** 2 px, radius 0,
## ground `line`. That is not this file's invention: it is byte-for-byte what
## `DccWidgets._style_slider()` gives every dock parameter row in the shell,
## off `DccTheme.ROLE["slider_track_h"]` (`[2, 3]`). Measured by
## `_wincensus_probe.gd` on the built tree, this window's two sliders read
## `track=2` at pointer and `track=2` at tablet, where the dock's read 2 and 3.
##
## **So there are two gaps and they are not the same size**, and only one of
## them is this file's:
##
## 1. `ROLE["slider_track_h"]`'s pair disagrees with the canvas at both ends
##    (2 and 3 against a measured 4), as do the radius and the ground token.
##    That is one constant and one shared factory in `dcc_theme.gd` /
##    `dcc_widgets.gd`, and it is where the fix belongs: repainting the two
##    sliders in this window to the canvas alone would make the asset library
##    the only place in the app drawing a 4 px rounded track, which is the
##    direction the owner's *"visually not the same"* asked us to stop going.
##    **Reported, not patched here.**
## 2. This copy does not read the tablet half of the pair at all -- the shared
##    factory takes `role_px("slider_track_h")` when `is_tablet()`, this one
##    is a literal 1 + 1. It is left matching the shared factory's *pointer*
##    output rather than half-corrected onto a constant that item 1 says is
##    itself wrong; whichever way `slider_track_h` is resolved, this call site
##    should be reading it and not restating it.
static func _style_slider(s: HSlider) -> void:
	var track := StyleBoxFlat.new()
	track.bg_color = DccTheme.c("line")
	track.content_margin_top = 1
	track.content_margin_bottom = 1
	s.add_theme_stylebox_override("slider", track)
	var filled := StyleBoxFlat.new()
	filled.bg_color = DccTheme.c("accent")
	s.add_theme_stylebox_override("grabber_area", filled)
	s.add_theme_stylebox_override("grabber_area_highlight", filled)
	s.add_theme_icon_override("grabber", ImageTexture.new())
	s.add_theme_icon_override("grabber_highlight", ImageTexture.new())
	s.add_theme_icon_override("grabber_disabled", ImageTexture.new())
	s.add_theme_constant_override("center_grabber", 1)

## A `70px label · control` inspector row (`W_INSP_LABEL`, canvas value).
static func _insp_row(parent: Control, label_text: String) -> HBoxContainer:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 10)
	var l := DccTheme.label(label_text, "text_dim", DccTheme.FS_SMALL)
	l.custom_minimum_size.x = W_INSP_LABEL
	l.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	row.add_child(l)
	parent.add_child(row)
	return row

## One-line delegator to `DccWidgets.pad`: wraps `parent` in a MarginContainer with the given left/top/right/bottom margins.
static func _pad(parent: Control, l: int, t: int, r: int, b: int) -> MarginContainer:
	return DccWidgets.pad(parent, l, t, r, b)

# ---------------------------------------------------------------------------
# Setup
# ---------------------------------------------------------------------------

## Builds the window once. Called by the shell right after construction, before
## the first `open()`. Makes it a borderless full-bleed dialog (the canvas's own
## 34 px bar replaces the title bar and OK button), turns off `wrap_controls` so
## contents cannot grow it, decides phone vs desktop composition, builds both the
## library and the slicer, and wires closing to `_close_slicer` so the engine-side
## sheet is always dropped. Must be called exactly once per instance.
func setup(host: DccApp, bridge: EngineBridge) -> void:
	_host = host
	_bridge = bridge
	title = "⧉ ASSET LIBRARY"
	get_ok_button().hide()   ## the window bar's own Close chip replaces it.
	## The canvas draws this as a full-bleed workspace with its own 34 px window
	## bar, not as a floating dialog with an OS title bar -- so the OS chrome
	## comes off and `_popup_full()` below sizes it under the app menu bar.
	borderless = true
	add_theme_stylebox_override("panel", DccTheme.panel("bg"))
	add_theme_constant_override("buttons_min_height", 0)
	add_theme_constant_override("margin", 0)
	## `AcceptDialog` enables `wrap_controls` in its constructor: the window
	## grows to its contents' minimum size on every `child_controls_changed()`,
	## and only ever grows. A full-bleed window sized by `_popup_full()` must
	## not, or one oversized child min -- for one frame -- pushes its own status
	## line past the bottom edge for good. Found on the Data manager rebuild
	## (2026-08-20); see that file's `setup()` for the measurement.
	wrap_controls = false
	size = Vector2i(1180, 760)
	min_size = Vector2i(1024, 640)
	## PH-12. Installs the rotation relay and reports whether the three columns
	## have to stack; also re-asserts `wrap_controls = false`, which this file
	## already set for its own reasons two lines up.
	_phone = DccWidgets.phone_window(self, host)
	## PH-12: two columns of ~168 dp each, so the canvas's 76 dp art band would
	## letterbox every tile. 120 keeps it near square and is inside the zoom
	## slider's own 56..132 range, so it is a starting point rather than a
	## second set of bounds.
	if _phone:
		_cell_px = 120.0
	_bridge.world_loaded.connect(func(): _refresh_pack_status())
	_build()
	_build_slicer_modal()
	size_changed.connect(_fit_to_width)
	## `1.0`, not `phone_scale()`: `phone_present()` applies the scale once as
	## the window's `content_scale_factor`, and applying it again here would
	## square it. Idempotent by meta-flag, so `_refresh_grid()`'s own re-fit
	## below only ever touches the cells it just made.
	if _phone:
		_host.phone_fit(self, 1.0)
		_host.phone_fit(_slicer, 1.0)
	## Escape / the titlebar X path -- the explicit Close chip handles the click
	## path, this handles the other two ways this dialog closes.
	close_requested.connect(_close_slicer)
	canceled.connect(_close_slicer)

## AS-13's `Assets ▸ Asset pack ▸` submenu (`menus.gd`'s `_assets()`) drives
## these four global, no-slot-context actions through the window's own real
## handlers rather than duplicating the dialog logic at the menu level.
func validate_now() -> void:
	_on_validate()

## Menu entry point: Apply to map, then refresh the pack status line.
func apply_to_map_now() -> void:
	_on_apply_to_map()
	_refresh_pack_status()

## Menu entry point (Assets ▸ Pack report…, AP-2): opens the window and shows
## the same report card as the inspector foot's Report chip.
func report_now() -> void:
	if not visible:
		open()
	_on_report()

## Menu entry point: runs the same Export pack .zip flow as the window bar chip.
func export_pack_now() -> void:
	_on_export_pack()

## Menu entry point: runs the same confirmed Clear library flow as the inspector foot.
func clear_library_now() -> void:
	_on_clear_library()

## The `FAMILIES` entry whose `key` matches, or an empty dictionary. Callers must test `is_empty()`; an unknown key is not an error.
func _family_by_key(key: String) -> Dictionary:
	for f in FAMILIES:
		if String(f["key"]) == key:
			return f
	return {}

## The reserved custom set a pin lives in (`cartalith_assets::pins::PINS_SET`).
const PINS_SET := "Pins"

## `as_family_slots(key)` for the rail, the grid and the totals, with Ruling FP's split: `pins` is the Custom family's `Pins`
## set, `custom` is everything else in it, every other key is the engine's list unchanged.
func _family_slots(key: String) -> Array:
	return family_slots_of(_bridge, key)

## `_family_slots` for a caller that has no window (the Assets menu's family counts): one definition of the split.
static func family_slots_of(bridge, key: String) -> Array:
	if key != "pins" and key != "custom":
		return bridge.as_family_slots(key)
	var out: Array = []
	for s in bridge.as_family_slots("custom"):
		if (String((s as Dictionary).get("set", "")) == PINS_SET) == (key == "pins"):
			out.append(s)
	return out

## The canvas's own placement: the window occupies everything below the app
## menu bar, which is what "map hidden while open" means in a shell that has no
## separate workspace stack for windows.
##
## Sized from the host Control's viewport rect, **not** `get_tree().root.size`
## -- see `data_manager_window.gd::_popup_full()` for the full finding. Short
## version: `Window.size` is physical pixels, an embedded subwindow's `Rect2i`
## is the parent viewport's 2D space, and on a HiDPI display the two differ by
## the content scale, which pops the window at twice the height it should be and
## drops its own status line off the bottom edge with no scroll that can reach
## it. Found during the Data manager rebuild (2026-08-20); this file had the
## same line and the same bug.
func _popup_full() -> void:
	## PH-12: a phone fills the screen *including* the app menu bar's band --
	## there is no desktop menu bar there to sit under (§13 relocates it into
	## the ⋯ overflow sheet), and the 34 px reserved for one is 125 physical px
	## of nothing at this density.
	if DccWidgets.phone_present(self, _host):
		return
	var vp: Vector2 = _host.get_viewport_rect().size if _host != null \
		else Vector2(get_tree().root.get_visible_rect().size)
	var top := DccTheme.H_MENU_BAR
	var w: int = maxi(int(vp.x), min_size.x)
	var h: int = maxi(int(vp.y) - top, min_size.y)
	popup(Rect2i(0, top, w, h))

## `family_key` scopes the family rail's selection (Assets ▸ Icon families ▸
## / Texture sets ▸ open the window this way); `open_slicer` opens the slicer
## modal on top, per §2.3's "opens the library window with the slicer modal
## already open."
func open(family_key: String = "", open_slicer: bool = false) -> void:
	_popup_full()
	_refresh_pack_status()
	if family_key != "" and not _family_by_key(family_key).is_empty():
		_select_family(family_key)
	elif _current_family == "":
		_select_family(String(FAMILIES[0]["key"]))
	if open_slicer:
		_open_slicer()
	_fit_to_width()

# ---------------------------------------------------------------------------
# Layout -- window bar / rail · grid · inspector / status line
# ---------------------------------------------------------------------------

## Assembles the three-column composition: window bar, (phone only) pane
## switcher, rail | grid | inspector, status line. On a phone the columns stack in
## a VBox and `_show_phone_pane` shows one at a time; the phone header is added
## last so it sits at the bottom of the stack.
func _build() -> void:
	var outer := VBoxContainer.new()
	outer.add_theme_constant_override("separation", 0)
	add_child(outer)

	outer.add_child(_build_window_bar())
	if _phone:
		outer.add_child(_build_phone_switcher())

	## PH-12: three columns on a pointer, three panes one at a time on a phone.
	## See the phone section at the top of this file for the arithmetic that
	## leaves no third option.
	var main: BoxContainer = VBoxContainer.new() if _phone else HBoxContainer.new()
	main.add_theme_constant_override("separation", 0)
	main.size_flags_vertical = Control.SIZE_EXPAND_FILL
	outer.add_child(main)

	_phone_rail = _build_family_rail()
	_phone_grid = _build_slot_grid()
	_phone_inspector = _build_inspector()
	main.add_child(_phone_rail)
	main.add_child(_phone_grid)
	main.add_child(_phone_inspector)

	outer.add_child(_build_status_line())
	if _phone:
		## The header a borderless window draws in place of the title bar it
		## gave up. Its subtitle tracks the pane, so `_show_phone_pane()` owns
		## the text from here on.
		_phone_title = DccWidgets.phone_head(outer, "Asset library", "families")
		_show_phone_pane("families")

## §13's *"docks become full-height sheets, one at a time"*, applied to a
## window whose three columns are exactly that shape. A segmented row rather
## than a `TabContainer`: the panes are already built and already own their own
## headers/bands, and a `TabContainer` would reparent them and draw a second
## one.
func _build_phone_switcher() -> Control:
	var wrap := PanelContainer.new()
	wrap.add_theme_stylebox_override("panel", DccTheme.panel("bg", {"bottom": 1}))
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 0)
	_pad(wrap, 8, 4, 8, 4).add_child(row)
	for spec in [["families", "FAMILIES"], ["slots", "SLOTS"], ["slot", "SLOT"]]:
		var key := String(spec[0])
		var b := Button.new()
		b.text = String(spec[1])
		b.focus_mode = Control.FOCUS_NONE
		b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		b.add_theme_font_override("font", DccTheme.mono(0))
		b.add_theme_font_size_override("font_size", DccTheme.FS_MICRO)
		b.pressed.connect(func(): _show_phone_pane(key))
		row.add_child(b)
		_phone_pane_buttons[key] = b
	return wrap

## The switcher follows the work: `_select_family()`, `_select_collection()`
## and `_select_unassigned()` all move to SLOTS, and focusing a slot moves to
## SLOT. Calling it with the pane already showing is a no-op except for the
## chip states, which is what makes it safe to call from every one of those.
func _show_phone_pane(pane: String) -> void:
	if not _phone:
		return
	_phone_pane = pane
	_phone_rail.visible = pane == "families"
	_phone_grid.visible = pane == "slots"
	_phone_inspector.visible = pane == "slot"
	for key in _phone_pane_buttons:
		var b: Button = _phone_pane_buttons[key]
		var on: bool = key == pane
		b.add_theme_stylebox_override("normal",
			DccTheme.flat(DccTheme.c("accent_wash")) if on else DccTheme.empty())
		b.add_theme_color_override("font_color",
			DccTheme.c("accent") if on else DccTheme.c("text_dim"))
	if _phone_title != null:
		var trail: Label = _phone_title.get_parent().get_child(1) as Label
		if trail != null:
			var fam := _family_by_key(_current_family)
			trail.text = {
				"families": "%d families · collections" % FAMILIES.size(),
				"slots": String(fam.get("title", "slots")) if not fam.is_empty() else "slots",
				"slot": _focused_uid if _focused_uid != "" else "no slot selected",
			}.get(pane, "")

## `⧉ ASSET LIBRARY · map hidden while open │ search · sort · slicer · select
## … Apply to map · Export pack .zip · Close ✕` -- the canvas's own order and
## its own chip treatment, not stock buttons.
func _build_window_bar() -> Control:
	var wrap := PanelContainer.new()
	wrap.add_theme_stylebox_override("panel", DccTheme.panel("bg", {"bottom": 1}))
	if not _phone:
		wrap.custom_minimum_size.y = H_BAR
	var pad := _pad(wrap, 16, 0, 16, 0)
	## PH-12. One row of a 340 px search well plus six chips asks for ~880 px of
	## minimum width; a phone has 393 dp, and a `BoxContainer` handed more
	## minimum than it has **overlaps** rather than clipping. Two rows, the
	## second an `HFlowContainer` so the chips wrap onto a third by themselves
	## rather than by a count hard-coded here.
	## `Container`, not `BoxContainer`: an `HFlowContainer` is a `Container`
	## directly, not a box, so the two branches below have no closer common
	## ancestor than this.
	var row: Container
	if _phone:
		pad.add_theme_constant_override("margin_top", 6)
		pad.add_theme_constant_override("margin_bottom", 6)
		var col := VBoxContainer.new()
		col.add_theme_constant_override("separation", 6)
		pad.add_child(col)
		row = HFlowContainer.new()
		row.add_theme_constant_override("h_separation", 6)
		row.add_theme_constant_override("v_separation", 6)
		var search_phone := LineEdit.new()
		search_phone.placeholder_text = SEARCH_PLACEHOLDER
		search_phone.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		_well(search_phone)
		_search_edit = search_phone
		search_phone.text_changed.connect(func(t: String): _search_text = t; _refresh_grid())
		col.add_child(search_phone)
		col.add_child(row)
	else:
		row = HBoxContainer.new()
		row.add_theme_constant_override("separation", 14)
		row.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		pad.add_child(row)

		var title_label := DccTheme.mono_label("⧉ ASSET LIBRARY", "accent", DccTheme.FS_SMALL, 1)
		title_label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		row.add_child(title_label)
		var sub := DccTheme.label("map hidden while open", "text_ghost", DccTheme.FS_SMALL)
		_hdr_sub = sub
		sub.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		row.add_child(sub)

		var divider := ColorRect.new()
		divider.color = DccTheme.c("line")
		divider.custom_minimum_size = Vector2(1, 16)
		divider.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		row.add_child(divider)

		var search := LineEdit.new()
		search.placeholder_text = SEARCH_PLACEHOLDER
		## canvas: `flex:1;max-width:340px` -- a MAXIMUM. `_fit_to_width()` sets
		## the real width, 160..340, from the room the window has.
		search.custom_minimum_size.x = 340
		_hdr_search = search
		_search_edit = search
		_hdr_row = row as HBoxContainer
		_well(search)
		search.text_changed.connect(func(t: String): _search_text = t; _refresh_grid())
		row.add_child(search)

	## The canvas draws this as `Sort: slot order ⌄` -- a chip with a caret.
	## An OptionButton *is* that once its stock slab is replaced, and it keeps
	## the live `_sort_mode` binding rather than reimplementing a popup.
	_sort_button = OptionButton.new()
	_sort_button.add_item("Sort: slot order")
	_sort_button.add_item("Sort: name")
	_sort_button.focus_mode = Control.FOCUS_NONE
	## **Through `_style_option()`, which this block used to reimplement.**
	## `_wincensus_probe.gd` on the built tree, before this change:
	##
	##   'Sort: slot order'  box-:["disabled"]
	##                       ink-:["font_pressed_color","font_disabled_color"]
	##
	## against the slicer's two `OptionButton`s in this same file, which go
	## through `_style_option()` and carry both -- **two treatments of one
	## control class inside one window**, which is the owner's 2026-09-07
	## *"all buttons and inputs are visually not the same"* in miniature. The
	## copy here was written first and `_style_option()` was extracted from it
	## for the slicer without this site being repointed, the same way
	## `_picker_button()` survived the "fix every button" pass.
	##
	## Two lines follow the call rather than being folded into it, and both are
	## departures kept **because they are geometry or an improvement**, stated
	## rather than silently lost:
	##
	## * `FS_SMALL`, not the factory's `FS_TINY`. This chip sits in the window
	##   bar beside `FS_SMALL` chips, not in the slicer's 66 px label column,
	##   and dropping it a step measured 140 -> 133 px wide at pointer.
	## * `font_hover_color`, which `_style_option()` does not set. Removing it
	##   would be a regression for the sake of uniformity; the honest direction
	##   is the factory gaining it, which is a change to a shared helper that
	##   the slicer's two dropdowns would also take and that this pass did not
	##   measure there.
	_style_option(_sort_button, false)
	_sort_button.add_theme_font_size_override("font_size", DccTheme.FS_SMALL)
	_sort_button.add_theme_color_override("font_hover_color", DccTheme.c("text_bright"))
	_sort_button.item_selected.connect(func(i: int): _sort_mode = i; _refresh_grid())
	DccWidgets.style_popup(_sort_button.get_popup())
	row.add_child(_sort_button)

	## PH-12: the same four chips, named shorter. Each label is its own minimum
	## width, and at 393 dp four full-length ones wrap onto three rows -- a
	## quarter of the screen spent on a toolbar. The short forms are the design
	## canvas's own vocabulary elsewhere (`Slice`, `Apply`, `.zip`), so this
	## abbreviates rather than renaming anything.
	_chip(row, ("%s Slicer…" if _phone else "%s Sprite sheet…") % DccIcons.SYMBOLS["panels"],
		func(): _open_slicer())

	_select_mode_btn = _chip(row, "", func(): _toggle_select_mode(), true)
	_select_mode_btn.tooltip_text = "Batch selection driving Tag/Collect/Rename/Duplicate/Delete in the grid header."

	## An expanding spacer is what pushes the three right-hand chips to the far
	## end of a row. An `HFlowContainer` has no far end -- it wraps -- so on a
	## phone the spacer would simply be one more item taking a whole line.
	if not _phone:
		row.add_child(DccTheme.spacer())

	_apply_btn = _chip(row, "Apply" if _phone else "Apply to map",
		func(): _on_apply_to_map(), false, 10, 4)
	_export_btn = _chip(row, "Export .zip" if _phone else "Export pack .zip",
		func(): _on_export_pack(), true, 10, 4)
	## Visual sweep (2026-08-20) caught the slicer modal left stranded on top of
	## the whole app -- `_slicer` is a child `Window` of this dialog, and a child
	## `Window`'s visibility is independent of its parent's, so closing the
	## library while the slicer was open used to leave it floating over every
	## surface opened afterward. Closing this window always closes the slicer.
	var close_chip := _chip(row, DccIcons.SYMBOLS["cross"] if _phone \
			else "Close %s" % DccIcons.SYMBOLS["cross"],
		func(): _close_slicer(); hide(), false, 10, 4)
	close_chip.add_theme_color_override("font_color", DccTheme.c("text_dim"))

	_update_select_count()
	return wrap

## Fits the desktop window to its own width (2026-09-24). At Godot's default
## 1152 px the window needed 1 403: a fixed 340 px search well in a 1 371 px
## header, and a 1 264 px body. The header half is here: the search well
## takes 160..340 px of whatever room the header has (the canvas's own
## MAX-width), and the "map hidden while open" note goes first when even 160
## does not fit. The body half is the grid pane's two text rows shrinking with
## an ellipsis (its tiles were only 354 px). `_alfit_probe.gd` proves both.
func _fit_to_width() -> void:
	if _phone or _hdr_row == null or _hdr_search == null:
		return
	var room := float(size.x) - 32.0
	var sep := float(_hdr_row.get_theme_constant("separation"))
	var others := func() -> float:
		var w := 0.0
		var n := 0
		for c in _hdr_row.get_children():
			if c is Control and (c as Control).visible:
				n += 1
				if c != _hdr_search:
					w += (c as Control).get_combined_minimum_size().x
		return w + sep * float(maxi(0, n - 1))
	if _hdr_sub != null:
		_hdr_sub.visible = true
		if room - float(others.call()) < 160.0:
			_hdr_sub.visible = false
	_hdr_search.custom_minimum_size.x = clampf(room - float(others.call()), 160.0, 340.0)


## Flips batch-selection mode and refreshes the Select chip and count. The flag also stops a phone tap from jumping to the SLOT pane.
func _toggle_select_mode() -> void:
	_select_mode = not _select_mode
	_update_select_count()

# -- family rail --------------------------------------------------------------

## The left column: FAMILIES band (its tooltip is `FAMILIES_NOTE`), the nine
## family rows grouped per `GROUP_ORDER`, the live Collections section with its
## pinned Unassigned imports row, and a foot with Import image… / Import pack….
## Stores the nodes later refreshes need; built once, refreshed in place.
func _build_family_rail() -> Control:
	var wrap := PanelContainer.new()
	## PH-12: a fixed 266 px column is 68% of a phone's 393 dp, and the pane it
	## is one of three of is full width there anyway.
	if _phone:
		wrap.size_flags_vertical = Control.SIZE_EXPAND_FILL
	else:
		wrap.custom_minimum_size.x = W_RAIL
	wrap.add_theme_stylebox_override("panel", DccTheme.panel("bg", {"right": 1}))
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 0)
	wrap.add_child(col)

	var band := _band(col, 14, 9)
	var head := DccTheme.mono_label("FAMILIES", "text_dim", DccTheme.FS_MICRO, 2, true)
	head.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	head.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	head.tooltip_text = FAMILIES_NOTE
	head.mouse_filter = Control.MOUSE_FILTER_STOP
	band.add_child(head)
	_rail_count_label = DccTheme.mono_label("%d" % FAMILIES.size(), "text_ghost", DccTheme.FS_MICRO)
	_rail_count_label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	_rail_count_label.tooltip_text = FAMILIES_NOTE
	_rail_count_label.mouse_filter = Control.MOUSE_FILTER_STOP
	band.add_child(_rail_count_label)

	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	col.add_child(scroll)
	var body := VBoxContainer.new()
	body.add_theme_constant_override("separation", 0)
	body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(body)

	## AP-9: Favourites and Recent, at the top of the rail, above the
	## families. Rows of the same three-column grammar as Unassigned imports,
	## because they are the same kind of thing: a browse view over slots, not
	## a family. At the top so the phone's FAMILIES pane, which is this rail,
	## shows them without a scroll (a browse shortcut below 4 groups of 9
	## families would sit under the fold on a phone).
	var qgp := _pad(body, 14, 7, 14, 4)
	qgp.add_child(DccTheme.mono_label("QUICK ACCESS", "text_ghost", DccTheme.FS_MICRO, 1))
	_build_pinned_row(body, "favourites", "★ Favourites",
		"Slots you starred in the inspector. Kept on this device across restarts; a starred slot from a pack that is not open now is kept, but not counted or shown until that pack is back.")
	_build_pinned_row(body, "recent", "Recent",
		"The last %d slots you opened in the inspector, newest first. Kept on this device across restarts." % DccSettings.MAX_RECENT_ASSETS)
	body.add_child(DccTheme.rule())

	var by_group: Dictionary = {}
	for fam in FAMILIES:
		var g := String(fam["group"])
		if not by_group.has(g):
			by_group[g] = []
		(by_group[g] as Array).append(fam)

	var first := true
	for g in GROUP_ORDER:
		var gp := _pad(body, 14, 7 if first else 10, 14, 4)
		gp.add_child(DccTheme.mono_label(String(g).to_upper(), "text_ghost", DccTheme.FS_MICRO, 1))
		first = false
		for f in by_group.get(g, []):
			_rail_row(body, f)

	## AS-12's Collections rail: `Family` above is the engine's own fixed
	## nine; collections are a live, unbounded, user-created set
	## (`as_batch_collect`/`as_collections`), so this section is rebuilt
	## in place (`_refresh_collections_rail`) rather than built once here.
	body.add_child(DccTheme.rule())
	var cgp := _pad(body, 14, 10, 14, 4)
	var cgp_row := HBoxContainer.new()
	cgp_row.add_theme_constant_override("separation", 6)
	cgp.add_child(cgp_row)
	var cgp_label := DccTheme.mono_label("COLLECTIONS", "text_ghost", DccTheme.FS_MICRO, 1)
	cgp_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	cgp_row.add_child(cgp_label)
	## AS-12's own gap: rows could be created (`as_batch_collect`) and browsed
	## (`as_collections`) but never removed outright -- `PARITY_AUDIT.md` §23
	## F13's `AssetCollections::drop_collection`, real and ported, had no
	## `#[func]` in front of it until this pass (`as_drop_collection`,
	## `ops_bridge.rs`). Deletes only the grouping, never the assets in it --
	## same distinction `remove_custom_slot`/`batch_delete` already draw
	## between a slot and its collection membership.
	_delete_collection_btn = _text_button(cgp_row, "Delete…", _on_delete_collection)
	## Backed by `as_drop_collection` (`ops_bridge.rs`).
	_delete_collection_btn.tooltip_text = "Select a collection below, then Delete… to remove the grouping. The assets inside it are untouched -- this only ungroups them."
	_build_unassigned_row(body)
	_collections_rail_body = VBoxContainer.new()
	_collections_rail_body.add_theme_constant_override("separation", 0)
	body.add_child(_collections_rail_body)
	_refresh_collections_rail()
	## After `_unassigned_row` exists, so its count populates on first build too.
	_refresh_rail_counts()

	col.add_child(DccTheme.rule())
	var foot_pad := _pad(col, 14, 9, 14, 9)
	var foot := HBoxContainer.new()
	foot.add_theme_constant_override("separation", 6)
	foot_pad.add_child(foot)
	_import_btn = _chip(foot, "Import image…", func(): _on_import_image(), false, 0, 5)
	_import_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_import_btn.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
	_refresh_import_button()
	var import_pack := _chip(foot, "Import pack…", func(): _host.open_asset_pack_picker(),
		false, 0, 5)
	## AP-1 (Ruling CQ Q1): the reference's header import -- onto the map AND
	## into this library. The menu's Open pack in library… is the library-only
	## form; the tooltip says which is which.
	import_pack.tooltip_text = "Loads a pack .zip onto the map and opens it in this library for editing. Assets ▸ Open pack in library… opens it here without changing the map. Slots that already hold art are only replaced after you confirm."
	import_pack.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	import_pack.add_theme_font_size_override("font_size", DccTheme.FS_TINY)

	return wrap

## The canvas's rail row: a 26 px code column, the family name, and the
## fill/capacity count -- three aligned columns, not one concatenated string.
## A `Button` hosts them so hover/press/keyboard behaviour is Godot's rather
## than hand-rolled on a panel.
func _rail_row(parent: Control, fam: Dictionary) -> void:
	var key := String(fam["key"])
	var btn := Button.new()
	## Deliberately *not* `flat` -- a flat Button draws no stylebox at all, so
	## the canvas's `background:rgba(224,163,74,.09)` on the selected row (and
	## the hover wash) simply never appeared. `normal` is an empty box instead,
	## which is what "flat" was reaching for.
	btn.focus_mode = Control.FOCUS_NONE
	btn.custom_minimum_size.y = 24
	btn.add_theme_stylebox_override("normal", DccTheme.empty())
	btn.add_theme_stylebox_override("hover", DccTheme.flat(DccTheme.c("line_soft")))
	btn.add_theme_stylebox_override("pressed", DccTheme.flat(DccTheme.c("accent_wash")))
	btn.pressed.connect(_select_family.bind(key))

	var row := HBoxContainer.new()
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_theme_constant_override("separation", 9)
	row.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	row.offset_left = 14
	row.offset_right = -14
	btn.add_child(row)

	var code := DccTheme.mono_label(String(fam["code"]), "text_ghost", DccTheme.FS_TINY)
	code.custom_minimum_size.x = 26
	code.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	code.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(code)
	var name_l := DccTheme.label(String(fam["title"]), "text", DccTheme.FS_SMALL)
	name_l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name_l.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	name_l.clip_text = true
	name_l.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(name_l)
	var count := DccTheme.mono_label("", "text_faint", DccTheme.FS_TINY)
	count.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	count.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(count)

	_rail_buttons[key] = {"button": btn, "code": code, "name": name_l, "count": count}
	parent.add_child(btn)

## Real fill counts (AS-08) on the rail itself, not just the grid --
## `as_family_slots` once per family, cheap enough to run on every
## `_refresh_pack_status()` (window open, and after `world_loaded`). The canvas
## paints an incomplete family's count in accent and a complete one's quiet.
func _refresh_rail_counts() -> void:
	var total_filled := 0
	var total_slots := 0
	for fam in FAMILIES:
		var key := String(fam["key"])
		var parts: Dictionary = _rail_buttons.get(key, {})
		if parts.is_empty():
			continue
		var slots: Array = _family_slots(key)
		var filled := 0
		for s in slots:
			if bool(s.get("filled", false)):
				filled += 1
		var capacity: int = slots.size() if bool(fam.get("custom", false)) \
			else (fam["slots"] as Array).size()
		total_filled += filled
		total_slots += capacity
		var count_label: Label = parts["count"]
		if bool(fam.get("custom", false)) and capacity == 0:
			count_label.text = "open"
			count_label.add_theme_color_override("font_color", DccTheme.c("text_ghost"))
		else:
			count_label.text = "%d/%d" % [filled, capacity]
			count_label.add_theme_color_override("font_color",
				DccTheme.c("text_faint") if filled >= capacity else DccTheme.c("accent"))
	## AS-12: the same `custom` pull above already has every unassigned slot in
	## it once `key == "custom"` runs, but `_refresh_unassigned_count()` is
	## also called on its own from `_select_family`/`_select_collection`-free
	## paths -- one extra `as_family_slots("custom")` per refresh is cheap
	## next to a PNG import or a batch op, so it isn't threaded through the
	## loop above just to save it.
	var unassigned := _refresh_unassigned_count()
	_refresh_pinned_counts()   ## AP-9
	## Ruling FP: this runs after every import, batch edit, pack import and clear, so the pin palette's Custom category is
	## re-read here and never shows a pin the library no longer holds.
	if _host != null and _host.has_method("notify_pins_changed"):
		_host.notify_pins_changed()
	if _status_pack != null:
		var info: Dictionary = _bridge.as_pack_info()
		var pack_name := String(info.get("name", ""))
		_status_pack.text = "%s · %d / %d slots · %d item%s%s%s" % [
			pack_name if pack_name != "" else "unnamed pack",
			total_filled, total_slots, int(info.get("total_items", 0)),
			"" if int(info.get("total_items", 0)) == 1 else "s",
			" · %d unassigned" % unassigned if unassigned > 0 else "",
			_on_device_readout()]

## Ruling FR: the library is kept on this device, so the status line says where and how big: `" · on this device, 12.4 MB"`,
## or `""` while the store is not open (a session-only library) or has not written anything yet. The size is the store's bytes
## on disk as of its last write (within a tick of the edit), formatted with one decimal.
func _on_device_readout() -> String:
	var n := _bridge.as_store_size()
	if n <= 0:
		return ""
	return " · on this device, " + (("%.1f MB" % (n / 1048576.0)) if n >= 1048576 else ("%.0f KB" % maxf(1.0, n / 1024.0)))

## Rebuilds the Collections rail from `as_collections()` -- unlike `FAMILIES`
## (a fixed compile-time list), collections are created/emptied at runtime by
## `as_batch_collect`/drag-and-drop, so this section is torn down and rebuilt
## rather than refreshed in place. Called on window open/`world_loaded`
## (`_refresh_pack_status`) and after anything that can change membership.
##
## Calls `_bridge.world_gen.as_collections()` directly rather than through a
## new `EngineBridge` wrapper -- every other `as_*` call in this file goes
## through one (`as_family_slots`/`as_slot_summary`/etc.), but `engine_bridge.gd`
## is a concurrently-edited file this pass, and `bridge.world_gen.<method>()`
## is an already-established escape hatch elsewhere (`app.gd`, `journey_
## planner_view.gd`, `new_world_dialog.gd` all do the same). `has_method`
## guards it the same defensive way `new_world_dialog.gd` does, so a binary
## built before this pass's `as_collections` addition degrades to "no
## collections yet" instead of a script error.
func _refresh_collections_rail() -> void:
	if _collections_rail_body == null:
		return
	for c in _collections_rail_body.get_children():
		_collections_rail_body.remove_child(c)
		c.queue_free()
	_collection_buttons.clear()
	var colls: Array = _bridge.world_gen.as_collections() \
		if _bridge.world_gen != null and _bridge.world_gen.has_method("as_collections") else []
	if colls.is_empty():
		var note := DccTheme.mono_label("none yet -- Collect… or drag tiles here",
			"text_faint", DccTheme.FS_TINY)
		note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		var np := _pad(_collections_rail_body, 14, 4, 14, 6)
		np.add_child(note)
		return
	for c in colls:
		_collection_row(_collections_rail_body, String(c["name"]), (c["uids"] as PackedStringArray).size())
	_phone_refit()   ## PH-12 -- see `_phone_refit()`.

## Same three-column grammar `_rail_row` draws for a family (code · name ·
## count), minus the code column -- collections have no engine-assigned code,
## unlike a family's `TX`/`BI`/etc. `CollectionRow`, not `Button.new()`,
## because this row is also a real drop target (its own class comment).
func _collection_row(parent: Control, coll_name: String, count: int) -> void:
	var btn := CollectionRow.new()
	btn.owner_window = self
	btn.coll_name = coll_name
	btn.focus_mode = Control.FOCUS_NONE
	btn.custom_minimum_size.y = 24
	btn.add_theme_stylebox_override("normal", DccTheme.empty())
	btn.add_theme_stylebox_override("hover", DccTheme.flat(DccTheme.c("line_soft")))
	btn.add_theme_stylebox_override("pressed", DccTheme.flat(DccTheme.c("accent_wash")))
	btn.tooltip_text = "Drag asset tiles here to add them to \"%s\"." % coll_name
	btn.pressed.connect(_select_collection.bind(coll_name))

	var row := HBoxContainer.new()
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_theme_constant_override("separation", 9)
	row.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	row.offset_left = 14
	row.offset_right = -14
	btn.add_child(row)

	var name_l := DccTheme.label(coll_name, "text", DccTheme.FS_SMALL)
	name_l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name_l.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	name_l.clip_text = true
	name_l.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(name_l)
	var count_l := DccTheme.mono_label("%d" % count, "text_faint", DccTheme.FS_TINY)
	count_l.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	count_l.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(count_l)

	_collection_buttons[coll_name] = {"button": btn, "name": name_l, "count": count_l}
	parent.add_child(btn)

## AS-12's pinned "Unassigned imports" row -- same three-column grammar as
## `_collection_row`, minus the drag-drop target: there is no engine primitive
## to *move* an item from a real slot into this bucket (only into/out of a
## collection, `as_batch_collect`; `as_move_item` of 2026-11-17 moves between slots of one kind but is not offered
## into this bucket), so this row is browse-only, matching the
## register's own honest scope ("a holding area", not a reassignment tool).
func _build_unassigned_row(parent: Control) -> void:
	var btn := Button.new()
	btn.focus_mode = Control.FOCUS_NONE
	btn.custom_minimum_size.y = 24
	btn.add_theme_stylebox_override("normal", DccTheme.empty())
	btn.add_theme_stylebox_override("hover", DccTheme.flat(DccTheme.c("line_soft")))
	btn.add_theme_stylebox_override("pressed", DccTheme.flat(DccTheme.c("accent_wash")))
	## Backed by `as_add_custom_slot`.
	btn.tooltip_text = "Imports made with no slot focused land here, set \"%s\". Drag a tile onto a Collections row, or Rename… it, to organise it from here." % UNASSIGNED_SET
	btn.pressed.connect(_select_unassigned)

	var row := HBoxContainer.new()
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_theme_constant_override("separation", 9)
	row.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	row.offset_left = 14
	row.offset_right = -14
	btn.add_child(row)

	var name_l := DccTheme.label("Unassigned imports", "text", DccTheme.FS_SMALL)
	name_l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name_l.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	name_l.clip_text = true
	name_l.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(name_l)
	var count_l := DccTheme.mono_label("0", "text_faint", DccTheme.FS_TINY)
	count_l.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	count_l.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(count_l)

	_unassigned_row = {"button": btn, "name": name_l, "count": count_l}
	parent.add_child(btn)

## AP-9: one pinned rail row (`key` "favourites" or "recent"), the Unassigned
## imports row's grammar: a `Button` hosting name and count.
func _build_pinned_row(parent: Control, key: String, title: String, tip: String) -> void:
	var btn := Button.new()
	btn.focus_mode = Control.FOCUS_NONE
	btn.custom_minimum_size.y = 24
	btn.add_theme_stylebox_override("normal", DccTheme.empty())
	btn.add_theme_stylebox_override("hover", DccTheme.flat(DccTheme.c("line_soft")))
	btn.add_theme_stylebox_override("pressed", DccTheme.flat(DccTheme.c("accent_wash")))
	btn.tooltip_text = tip
	btn.pressed.connect(_select_pinned.bind(key))
	var row := HBoxContainer.new()
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_theme_constant_override("separation", 9)
	row.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	row.offset_left = 14
	row.offset_right = -14
	btn.add_child(row)
	var name_l := DccTheme.label(title, "text", DccTheme.FS_SMALL)
	name_l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name_l.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	name_l.clip_text = true
	name_l.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(name_l)
	var count_l := DccTheme.mono_label("0", "text_faint", DccTheme.FS_TINY)
	count_l.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	count_l.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(count_l)
	_pinned_rows[key] = {"button": btn, "name": name_l, "count": count_l}
	parent.add_child(btn)

## AP-9: the stored uids of one pinned list, as `DccSettings` keeps them.
static func _pinned_uids(key: String) -> PackedStringArray:
	return DccSettings.asset_favourites() if key == "favourites" else DccSettings.asset_recent()

## AP-9: each pinned row's count is how many of its stored slots this
## session's library knows (`as_slot_summary` ok); a stored uid it does not
## know (a custom slot of a pack not open now) is not counted, and is named in
## the row's tooltip instead.
func _refresh_pinned_counts() -> void:
	for key in _pinned_rows:
		var parts: Dictionary = _pinned_rows[key]
		var stored := _pinned_uids(String(key))
		var known := 0
		for uid in stored:
			if bool(_bridge.as_slot_summary(uid).get("ok", false)):
				known += 1
		var count_l: Label = parts["count"]
		count_l.text = "%d" % known
		count_l.add_theme_color_override("font_color",
			DccTheme.c("accent") if known > 0 else DccTheme.c("text_faint"))
		var btn: Button = parts["button"]
		var base_tip := btn.tooltip_text.split("\n")[0]
		btn.tooltip_text = base_tip if stored.size() == known else \
			"%s\n%d not in this library now." % [base_tip, stored.size() - known]

## AP-9: washes the pinned row `key` (and clears the other); `""` clears both.
func _highlight_pinned_rows(key: String) -> void:
	for k in _pinned_rows:
		var parts: Dictionary = _pinned_rows[k]
		var on: bool = k == key
		(parts["button"] as Button).add_theme_stylebox_override("normal",
			DccTheme.flat(DccTheme.c("accent_wash")) if on else DccTheme.empty())
		(parts["name"] as Label).add_theme_color_override("font_color",
			DccTheme.c("text_bright") if on else DccTheme.c("text"))

## AP-9: selects a pinned list the way `_select_collection` selects a
## collection: clears the other rail selections and shows its slots.
func _select_pinned(key: String) -> void:
	_current_pinned = key
	_current_collection = ""
	_current_family = ""
	_current_unassigned = false
	_highlight_collection_row("")
	_highlight_unassigned_row(false)
	_highlight_pinned_rows(key)
	for k in _rail_buttons:
		var parts: Dictionary = _rail_buttons[k]
		(parts["button"] as Button).add_theme_stylebox_override("normal", DccTheme.empty())
		(parts["code"] as Label).add_theme_color_override("font_color", DccTheme.c("text_ghost"))
		(parts["name"] as Label).add_theme_color_override("font_color", DccTheme.c("text"))
	_selected.clear()
	_last_index = -1
	_focused_uid = ""
	_preview_index = 0
	_refresh_grid()
	_refresh_inspector()
	_refresh_import_button()
	_show_phone_pane("slots")   ## PH-12, as `_select_family()`.

## AP-9: records `uid` as just used (the Recent list) and refreshes the rail
## counts. The grid is not rebuilt, even in the Recent view, so a tile never
## moves under the pointer that pressed it; the next visit shows the new order.
func _note_recent(uid: String) -> void:
	DccSettings.remember_asset(uid)
	_refresh_pinned_counts()

## AP-9: stars or unstars the focused slot, then refreshes the star, the rail
## counts and, when Favourites is the current view, the grid.
func _on_toggle_favourite() -> void:
	if _focused_uid == "":
		return
	var on := DccSettings.toggle_asset_favourite(_focused_uid)
	_refresh_star()
	_refresh_pinned_counts()
	if _current_pinned == "favourites":
		_refresh_grid()
	_host.set_status("hint", "%s %s Favourites" % [
		String(_bridge.as_slot_summary(_focused_uid).get("name", _focused_uid)),
		"added to" if on else "removed from"], "accent")

## AP-9: the star's glyph and tooltip for the focused slot.
func _refresh_star() -> void:
	if _insp_star == null:
		return
	_insp_star.visible = _focused_uid != ""
	var on := DccSettings.asset_favourites().has(_focused_uid)
	_insp_star.text = "★" if on else "☆"
	_insp_star.tooltip_text = "Remove from Favourites" if on else "Add to Favourites"
	_insp_star.add_theme_color_override("font_color", DccTheme.c("accent") if on else DccTheme.c("text_dim"))

## Live count of custom slots sitting in `UNASSIGNED_SET` -- folded into
## `_refresh_rail_counts()` (called after every import/batch op already)
## rather than given its own call site.
func _refresh_unassigned_count() -> int:
	var n := 0
	for s in _bridge.as_family_slots("custom"):
		if String(s.get("set", "")) == UNASSIGNED_SET:
			n += 1
	if not _unassigned_row.is_empty():
		var count_l: Label = _unassigned_row["count"]
		count_l.text = "%d" % n
		count_l.add_theme_color_override("font_color",
			DccTheme.c("accent") if n > 0 else DccTheme.c("text_faint"))
	return n

## Washes the Unassigned imports rail row when `on`, clearing it otherwise. A no-op before the row is built.
func _highlight_unassigned_row(on: bool) -> void:
	if _unassigned_row.is_empty():
		return
	var btn: Button = _unassigned_row["button"]
	var name_l: Label = _unassigned_row["name"]
	btn.add_theme_stylebox_override("normal",
		DccTheme.flat(DccTheme.c("accent_wash")) if on else DccTheme.empty())
	name_l.add_theme_color_override("font_color",
		DccTheme.c("text_bright") if on else DccTheme.c("text"))

## Selects the Unassigned imports bucket the same way `_select_family`/
## `_select_collection` select their own rail entries.
func _select_unassigned() -> void:
	_current_unassigned = true
	_current_collection = ""
	_current_family = ""
	_current_pinned = ""
	_highlight_pinned_rows("")
	_highlight_collection_row("")
	_highlight_unassigned_row(true)
	for k in _rail_buttons:
		var parts: Dictionary = _rail_buttons[k]
		(parts["button"] as Button).add_theme_stylebox_override("normal", DccTheme.empty())
		(parts["code"] as Label).add_theme_color_override("font_color", DccTheme.c("text_ghost"))
		(parts["name"] as Label).add_theme_color_override("font_color", DccTheme.c("text"))
	_selected.clear()
	_last_index = -1
	_focused_uid = ""
	_preview_index = 0
	_refresh_grid()
	_refresh_inspector()
	_refresh_import_button()
	_show_phone_pane("slots")   ## PH-12, as `_select_family()`.

## AS-12's unassigned-mode grid: entries are exactly the custom slots
## `_refresh_unassigned_count` counts, so the two can never disagree.
func _refresh_grid_unassigned() -> void:
	_slot_state.clear()
	var entries: Array = []
	for s in _bridge.as_family_slots("custom"):
		if String(s.get("set", "")) != UNASSIGNED_SET:
			continue
		var uid := String(s["uid"])
		_slot_state[uid] = s
		entries.append({
			"uid": uid,
			"id": String(s["id"]),
			"name": String(s["name"]),
			"code": "UN-%02d" % [entries.size() + 1],
		})
	_slot_order = entries
	for entry in entries:
		_grid.add_child(_build_cell(entry))
	_grid_header.text = "UNASSIGNED IMPORTS · %d ITEM%s" % [entries.size(), "" if entries.size() == 1 else "S"]
	_refresh_selection_visuals()

## Selects a collection the same way `_select_family` selects a family --
## clears the other rail's highlight, resets the grid selection, and switches
## `_refresh_grid` into collection mode.
func _select_collection(coll_name: String) -> void:
	_current_collection = coll_name
	_current_family = ""
	_current_unassigned = false
	_current_pinned = ""
	_highlight_pinned_rows("")
	_highlight_unassigned_row(false)
	for k in _rail_buttons:
		var parts: Dictionary = _rail_buttons[k]
		(parts["button"] as Button).add_theme_stylebox_override("normal", DccTheme.empty())
		(parts["code"] as Label).add_theme_color_override("font_color", DccTheme.c("text_ghost"))
		(parts["name"] as Label).add_theme_color_override("font_color", DccTheme.c("text"))
	_highlight_collection_row(coll_name)
	_selected.clear()
	_last_index = -1
	_focused_uid = ""
	_preview_index = 0
	_refresh_grid()
	_refresh_inspector()
	_refresh_import_button()
	_show_phone_pane("slots")   ## PH-12, as `_select_family()`.

## Highlights only the collection row named `coll_name`; passing `""` clears every collection highlight.
func _highlight_collection_row(coll_name: String) -> void:
	for k in _collection_buttons:
		var parts: Dictionary = _collection_buttons[k]
		var on: bool = k == coll_name
		(parts["button"] as Button).add_theme_stylebox_override("normal",
			DccTheme.flat(DccTheme.c("accent_wash")) if on else DccTheme.empty())
		(parts["name"] as Label).add_theme_color_override("font_color",
			DccTheme.c("text_bright") if on else DccTheme.c("text"))

## `SlotCell._get_drag_data`'s own query: drag the whole current selection if
## this tile is part of one and it's a real multi-selection, otherwise just
## this one tile -- matches how the batch buttons already read "the current
## selection, or nothing" (`_selected_uids`).
func _drag_uids_for(uid: String) -> PackedStringArray:
	if _selected.size() > 1 and _selected.has(uid):
		var out := PackedStringArray()
		for u in _selected:
			out.append(String(u))
		return out
	return PackedStringArray([uid])

## `CollectionRow._drop_data`'s callback: real engine call, same one
## `_on_batch_collect`'s prompt uses, just skipping the prompt because the
## target collection is exactly the row the drag landed on.
func _on_drop_uids_on_collection(coll_name: String, uids: Array) -> void:
	if uids.is_empty():
		return
	var uid_arr := PackedStringArray()
	for u in uids:
		uid_arr.append(String(u))
	_bridge.as_batch_collect(uid_arr, coll_name)
	_dirty = true
	_host.set_status("hint",
		"added %d asset(s) to \"%s\" (drag-and-drop)" % [uid_arr.size(), coll_name], "accent")
	_refresh_collections_rail()
	_refresh_inspector()
	_refresh_status_line()

## The Collections header's "Delete…" button (`PARITY_AUDIT.md` §23 F13):
## drops the rail's currently-selected collection.
##
## **Now through the bridge.** This used to call `world_gen` directly, and the
## reason it gave -- "that file is a concurrently-edited file this pass" --
## expired when `EngineBridge.as_drop_collection()` landed. Reaching around
## the bridge is not free: the wrapper's `_has()` probe is what records a
## missing binding in `missing_bindings()`, the shell's own staleness
## fingerprint, so a direct call makes a stale binary look healthy from the
## one place that reports on it. The local `world_gen == null` test goes with
## it -- `EngineBridge` constructs `world_gen` at declaration and replaces it
## in `close_world()`; it is never null.
##
## `as_collections` below still calls through, because no wrapper exists for
## it yet and adding one is an `engine_bridge.gd` change.
func _on_delete_collection() -> void:
	if _current_collection == "":
		_host.set_status("hint", "select a collection first, then Delete…", "text_ghost")
		return
	var coll_name := _current_collection
	## Variant B. `MEMBERS` is the collection's own uid list, read back through
	## the same `as_collections()` call `_refresh_collections_rail()` uses; the
	## row is omitted rather than shown as `0` on a binary that lacks it.
	var members := -1
	if _bridge.world_gen != null and _bridge.world_gen.has_method("as_collections"):
		## `as_collections()` yields `{name: String, uids: PackedStringArray}`
		## per entry (`cartalith-godot::lib.rs::as_collections`) -- read as a
		## `PackedStringArray`, not an `Array`, because the cast between the
		## two fails rather than converting.
		for entry in (_bridge.world_gen.as_collections() as Array):
			var e := entry as Dictionary
			if String(e.get("name", "")) == coll_name and e.has("uids"):
				members = (e["uids"] as PackedStringArray).size()
	var card := DccWidgets.modal_card(self, "Delete collection", DccWidgets.MODAL_DESTRUCTIVE)
	DccWidgets.modal_prose(card["body"],
		"Remove the \"%s\" collection." % coll_name)
	var stats := DccWidgets.modal_inset(card["body"], true)
	DccWidgets.modal_stat(stats, "collection", coll_name)
	if members >= 0:
		DccWidgets.modal_stat(stats, "members", str(members))
	else:
		## Names the missing `as_collections()` binding.
		DccWidgets.modal_stat_absent(stats, "members",
			"collection membership is not available in this version of Cartalith")
	DccWidgets.modal_foot(card["body"],
		"the assets in it are not deleted — only the grouping is")
	DccWidgets.modal_choices(card, {
		"cancel": "Cancel",
		"destructive": {"text": "Delete \"%s\"" % coll_name, "on": func():
			_bridge.as_drop_collection(coll_name)
			_dirty = true
			_current_collection = ""
			_highlight_collection_row("")
			_host.set_status("hint", "deleted collection \"%s\"" % coll_name, "accent")
			_refresh_collections_rail()
			_refresh_grid()
			_refresh_status_line()},
	})
	DccWidgets.modal_present(card, _host)

## "Import image…" targets whichever slot is focused in the grid; with none
## focused it still works (AS-12), landing the file in a fresh custom slot
## under `UNASSIGNED_SET` instead of doing nothing.
func _refresh_import_button() -> void:
	if _import_btn == null:
		return
	_import_btn.disabled = false
	if _focused_uid == "":
		_import_btn.tooltip_text = "No slot focused -- lands in Unassigned imports instead."
	else:
		_import_btn.tooltip_text = "Import a PNG into %s." % _focused_uid

## `replace_first` empties the slot's first variant once the new image is in --
## the inspector's Replace…, built out of `as_import_item` + `as_remove_item`
## rather than a binding that does not exist. Import order matters: the new
## bytes have to land successfully *before* anything is removed. Only ever
## called with a real `_focused_uid` (the inspector's Replace… chip is itself
## disabled while `item_count == 0`), so the AS-12 unassigned branch below is
## the plain "Import image…" path (`replace_first == false`) alone.
func _on_import_image(replace_first: bool = false) -> void:
	if replace_first and _focused_uid == "":
		return
	var target_uid := _focused_uid
	var into_unassigned := target_uid == ""
	## `DccBrowseDialog`, not a stock `FileDialog` -- see `_picker_start_dir()`
	## for the one thing that had to be decided rather than translated.
	DccBrowseDialog.choose_file(self,
		"Replace image" if replace_first else "Import image",
		PackedStringArray(["png"]), _picker_start_dir(),
		("replaces the first variant of %s" % target_uid) if replace_first
			else ("lands in %s" % (UNASSIGNED_SET if into_unassigned else target_uid)),
		func(path: String):
			var bytes := FileAccess.get_file_as_bytes(path)
			var uid := target_uid
			if into_unassigned:
				## AS-12: no slot was focused, so this file gets a fresh custom
				## slot of its own under the reserved "Unassigned imports" set --
				## `as_add_custom_slot` is the real engine call that bucket sits
				## on, same as every other custom slot.
				var made: Dictionary = _bridge.as_add_custom_slot(path.get_file().get_basename(), UNASSIGNED_SET)
				uid = String(made.get("uid", ""))
			var result: Dictionary = _bridge.as_import_item(uid, path.get_file(), bytes)
			if bool(result.get("ok", false)):
				if replace_first:
					_bridge.as_remove_item(uid, 0)
				_dirty = true
				var colour_note := colour_note_for(result)
				_host.set_status("hint", "imported %s%s%s" % [
					path.get_file(), " → Unassigned imports" if into_unassigned else "",
					(" · " + colour_note) if colour_note != "" else ""],
					"warn" if not (result.get("colour", {}) as Dictionary).get("warnings", PackedStringArray()).is_empty() else "accent")
				_preview_index = 0
				if into_unassigned:
					_current_unassigned = true
					_current_collection = ""
					_current_family = ""
					_highlight_collection_row("")
					_highlight_unassigned_row(true)
					for k in _rail_buttons:
						var parts: Dictionary = _rail_buttons[k]
						(parts["button"] as Button).add_theme_stylebox_override("normal", DccTheme.empty())
						(parts["code"] as Label).add_theme_color_override("font_color", DccTheme.c("text_ghost"))
						(parts["name"] as Label).add_theme_color_override("font_color", DccTheme.c("text"))
					_focused_uid = uid
				_refresh_grid()
				_refresh_inspector()
				_refresh_rail_counts()
				_refresh_status_line()
			else:
				_host.set_status("hint", "import failed — %s" % String(result.get("error", "unknown error")), "warn"))

## Ruling FP: "Add pin…". Picks a PNG or SVG, asks for a name (defaulting to the file's) and a colour, and adds it to the library's
## Pins category (`as_pin_add`). An SVG is rasterised here (Godot's own SVG loader, at 256 px on the longer side, never over 1024)
## and handed over as a PNG: the engine reads PNG only, and says so for anything else.
func _on_add_pin() -> void:
	DccBrowseDialog.choose_file(self, "Add a pin", PackedStringArray(["png", "svg"]), _picker_start_dir(),
		"a PNG or SVG becomes a new pin in the Custom category",
		func(path: String):
			var png := pin_png_from_file(path)
			if png.is_empty():
				_host.set_status("hint", "could not read %s as a PNG or SVG picture" % path.get_file(), "warn")
				return
			var default_name := path.get_file().get_basename().replace("_", " ").replace("-", " ").strip_edges()
			prompt_pin("Add a pin", default_name, Color.html("#c0a040"), func(pin_name: String, color: Color):
				add_pin_from_png(pin_name, color, png)))

## The picture bytes of `path` as a PNG: a PNG is read as it is, an SVG is rasterised, anything else (or a file that will not
## load) is an empty array. A pure helper, so the probes feed it a file.
static func pin_png_from_file(path: String) -> PackedByteArray:
	var bytes := FileAccess.get_file_as_bytes(path)
	if bytes.is_empty():
		return PackedByteArray()
	if path.get_extension().to_lower() != "svg":
		return bytes
	var img := Image.new()
	if img.load_svg_from_buffer(bytes, 1.0) != OK or img.is_empty():
		return PackedByteArray()
	var longest := maxi(img.get_width(), img.get_height())
	var want := 256.0 / float(longest)
	if longest > 1024:
		want = 1024.0 / float(longest)
	if absf(want - 1.0) > 0.01:
		var sharp := Image.new()
		if sharp.load_svg_from_buffer(bytes, want) == OK and not sharp.is_empty():
			img = sharp
	return img.save_png_to_buffer()

## The add-or-edit card: a name field and a colour button; `on_ok(name, colour)` runs on OK with a non-empty name.
func prompt_pin(card_title: String, default_name: String, default_colour: Color, on_ok: Callable) -> void:
	var card := DccWidgets.modal_card(self, card_title, DccWidgets.MODAL_CONFIRM, 360)
	DccWidgets.modal_prose(card["body"], "Name the pin and choose its colour (its frame in the pin palette).")
	var le := LineEdit.new()
	le.name = "PinNameField"
	le.text = default_name
	le.max_length = 40
	le.select_all_on_focus = true
	DccWidgets.well(le)
	card["body"].add_child(le)
	var cp := ColorPickerButton.new()
	cp.name = "PinColourField"
	cp.color = default_colour
	cp.edit_alpha = false
	cp.custom_minimum_size = Vector2(120, 30)
	card["body"].add_child(cp)
	DccWidgets.modal_choices(card, {
		"cancel": "Cancel",
		"safe": {"text": "Add pin", "on": func():
			var t := le.text.strip_edges()
			if t != "":
				on_ok.call(t, cp.color)},
	})
	le.text_submitted.connect(func(_t: String):
		var d: Callable = card["dialog"].get_meta("dcc_modal_default", Callable())
		if d.is_valid():
			d.call())
	DccWidgets.modal_present(card, _host)
	le.grab_focus.call_deferred()

## Adds the pin and shows it: the one path the card and the probes share. Reports the engine's reason on a refusal.
func add_pin_from_png(pin_name: String, color: Color, png: PackedByteArray) -> Dictionary:
	var r: Dictionary = _bridge.as_pin_add(pin_name, "#" + color.to_html(false), png)
	if bool(r.get("ok", false)):
		_dirty = true
		_focused_uid = String(r["uid"])
		_host.set_status("hint", "added the pin \"%s\" · it is in the pin palette's Custom category" % pin_name, "accent")
		_select_family("pins")
		_focused_uid = String(r["uid"])
		_refresh_grid()
		_refresh_inspector()
		_refresh_rail_counts()
		_refresh_status_line()
	else:
		_host.set_status("hint", "could not add the pin — %s" % String(r.get("error", "unknown error")), "warn")
	return r

## Ruling FP: the inspector's Apply. Renames and recolours the focused pin; its uid follows the name.
func _on_pin_apply() -> void:
	if _focused_uid == "":
		return
	var r: Dictionary = _bridge.as_pin_update(_focused_uid, _insp_pin_name.text, "#" + _insp_pin_color.color.to_html(false))
	if bool(r.get("ok", false)):
		_dirty = true
		_focused_uid = String(r["uid"])
		_host.set_status("hint", "pin updated · pins already placed keep their saved copy", "accent")
		_refresh_grid()
		_refresh_inspector()
		_refresh_rail_counts()
		_refresh_status_line()
	else:
		_host.set_status("hint", "could not update the pin — %s" % String(r.get("error", "unknown error")), "warn")

## AS-07: the Scale slider / Pan X / Pan Y spinboxes writing live, straight
## through `as_set_item_transform`. Only the preview repaints here -- the
## reference's own `alScale.oninput` repaints its canvas (`this.paint()`) and
## leaves the grid card stale until the next full render, so this matches
## rather than rebuilding `_refresh_grid()` on every drag tick.
func _on_insp_transform_changed() -> void:
	if _insp_syncing or _focused_uid == "":
		return
	var ok: bool = _bridge.as_set_item_transform(_focused_uid, _preview_index,
		_insp_scale.value / 100.0, _insp_pan_x.value, _insp_pan_y.value)
	if not ok:
		return
	_dirty = true
	_insp_scale_readout.text = "%d%%" % int(roundf(_insp_scale.value))
	var preview_png: PackedByteArray = _bridge.as_thumbnail_png(_focused_uid, _preview_index, 256)
	if preview_png.size() > 0:
		var pimg := Image.new()
		if pimg.load_png_from_buffer(preview_png) == OK:
			_insp_preview.thumb = ImageTexture.create_from_image(pimg)
			_insp_preview.queue_redraw()

## AS-07's Fit/Reset buttons -- `as_reset_item_transform` does the actual
## `defaultTransform()`/`fitToBottom` arithmetic (reference `alFit`/`alReset`,
## line 27347-27348) so this stays "no numbers in GDScript"; both are
## discrete clicks, so (unlike the live slider) a full re-render is cheap and
## matches the reference's own `this.render(); AssetBrowserUI.buildGrid();`.
func _on_insp_fit_or_reset(fit: bool) -> void:
	if _focused_uid == "":
		return
	var result: Dictionary = _bridge.as_reset_item_transform(_focused_uid, _preview_index, fit)
	if not bool(result.get("ok", false)):
		return
	_dirty = true
	_refresh_grid()
	_refresh_inspector()

# -- slot grid ----------------------------------------------------------------

## The middle column: heading band with selection count and the five batch
## verbs, the scrolling tile grid, and a foot with the drag hint and zoom slider.
## Desktop uses `GRID_COLS` columns; phone uses `PHONE_GRID_COLS` and moves the
## verbs to their own wrapping row. The zoom slider range (56..132 px) is a
## labelled judgement and brackets the phone's 120 px default; it only sets
## `_cell_px` and re-renders.
func _build_slot_grid() -> Control:
	var wrap := PanelContainer.new()
	wrap.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	## PH-12: in the phone `VBoxContainer` the three panes stack, so the axis
	## that has to expand is the vertical one -- without this the pane collapses
	## to its own minimum (measured: a 12 px scroll viewport) and the grid is a
	## scrollbar with nothing under it.
	if _phone:
		wrap.size_flags_vertical = Control.SIZE_EXPAND_FILL
	wrap.add_theme_stylebox_override("panel", DccTheme.panel("bg", {"right": 1}))
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 0)
	wrap.add_child(col)

	var band := _band(col, 16, 14)
	_grid_header = DccTheme.mono_label("", "text_dim", DccTheme.FS_MICRO, 2, true)
	_grid_header.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_grid_header.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	## Shrinks with an ellipsis rather than holding the pane open: its full
	## width (265 px) was one of two rows that set the grid pane's 668 px
	## minimum (2026-09-24, `_alfit_probe.gd`). The tooltip keeps the text.
	if not _phone:
		_grid_header.clip_text = true
		_grid_header.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		## Five sites set this text; mirroring it on every redraw keeps the
		## truncated title readable in full without touching each of them.
		_grid_header.draw.connect(func() -> void: _grid_header.tooltip_text = _grid_header.text)
	band.add_child(_grid_header)
	## PH-12: `TX · SPLAT CHANNELS · 0 OF 7 FILLED` is a `Label`, and
	## `phone_fit()`'s ellipsis pass only reaches `Button`s -- so on a phone this
	## one heading contributed its full natural width to a 393 dp column.
	_grid_header.clip_text = _phone
	_select_count_label = DccTheme.mono_label("0 SELECTED", "accent", DccTheme.FS_MICRO, 1, true)
	_select_count_label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	band.add_child(_select_count_label)
	## The canvas folds the batch verbs into this band as quiet text rather
	## than giving them a row of filled slabs of their own.
	##
	## PH-12: five verbs plus the heading plus the count is a 544 dp row, and a
	## `Window` cannot be narrower than its content's minimum -- measured, this
	## one row alone was what pushed the whole window 151 dp wider than the
	## screen and took `Apply to map` and the SLOT tab off the right edge with
	## it. On a phone the verbs get their own wrapping row under the band; they
	## are still the same five buttons, at the same 44 dp the tap floor gives
	## them, and `_refresh_batch_buttons()` still greys them with no selection.
	var verbs: Container
	if _phone:
		var verbs_flow := HFlowContainer.new()
		verbs_flow.add_theme_constant_override("h_separation", 4)
		verbs_flow.add_theme_constant_override("v_separation", 2)
		_pad(col, 12, 0, 12, 4).add_child(verbs_flow)
		verbs = verbs_flow
	else:
		var verbs_row := HBoxContainer.new()
		verbs_row.add_theme_constant_override("separation", 2)
		verbs_row.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		band.add_child(verbs_row)
		verbs = verbs_row
	_batch_buttons["tag"] = _text_button(verbs, "Tag…", func(): _on_batch_tag())
	_batch_buttons["collect"] = _text_button(verbs, "Collect…", func(): _on_batch_collect())
	_batch_buttons["rename"] = _text_button(verbs, "Rename…", func(): _on_batch_rename())
	_batch_buttons["duplicate"] = _text_button(verbs, "Duplicate", func(): _on_batch_duplicate())
	_batch_buttons["delete"] = _text_button(verbs, "Delete", func(): _on_batch_delete())
	_add_pin_btn = _text_button(verbs, "Add pin…", func(): _on_add_pin())
	_add_pin_btn.name = "AddPin"
	_add_pin_btn.tooltip_text = "Import a PNG or SVG as a new map pin: it joins the pin palette's Custom category in every world."
	_add_pin_btn.visible = false
	_refresh_batch_buttons()

	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	col.add_child(scroll)
	var grid_pad := _pad(scroll, 16, 16, 16, 16)
	grid_pad.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_grid = GridContainer.new()
	## PH-12: six columns across 393 dp is a 55 dp tile, smaller than the tap
	## floor the tile itself has to clear -- and the caption strip under each
	## one carries a two-letter code plus a slot name. Two columns keeps the
	## default 76 dp art band square-ish and the caption readable.
	_grid.columns = PHONE_GRID_COLS if _phone else GRID_COLS
	_grid.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_grid.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	_grid.add_theme_constant_override("h_separation", TILE_GAP)
	_grid.add_theme_constant_override("v_separation", TILE_GAP)
	grid_pad.add_child(_grid)

	col.add_child(DccTheme.rule())
	var foot_pad := _pad(col, 16, 8, 16, 8)
	var foot := HBoxContainer.new()
	foot.add_theme_constant_override("separation", 22)
	foot_pad.add_child(foot)
	## Drag a tile onto a Collections-rail row to add it (real,
	## `CollectionRow`/`SlotCell._get_drag_data`, AS-12). Drag-onto-a-SLOT
	## specifically -- i.e. dropping a file from outside Godot to fill it --
	## stays unwired. Godot's two drag-and-drop systems are unrelated: an OS file
	## drop reaches `Window.files_dropped`, never a Control's
	## `_can_drop_data`/`_drop_data` (those two are in-app-drag-only, which is
	## exactly what tile-onto-collection uses). That makes the slot the wrong
	## listener, not an impossible one -- `open_project_dialog.gd` receives OS
	## drops on `files_dropped` from the same `AcceptDialog` base this window
	## has. The missing half is hit-testing the drop point against the grid.
	## Said plainly, and without claiming an impossibility that is not one.
	var drop_hint := DccTheme.mono_label("drag a tile onto a Collection to add it",
		"text_faint", DccTheme.FS_TINY)
	## `as_batch_collect` backs the tile-drag path; `Window.files_dropped` fires
	## for an OS file drop but nothing hit-tests it against the grid slots yet.
	drop_hint.tooltip_text = "Drag one or more selected tiles onto a Collections row. Dropping a file from outside the app onto a slot does not work yet; use Import image… instead."
	drop_hint.mouse_filter = Control.MOUSE_FILTER_STOP
	## PH-12: both foot hints describe pointer modifiers. `⇧-click ranges ·
	## Ctrl-click adds` has no touch equivalent at all, and the drop hint's
	## tooltip -- which is where its real disclosure lives -- is unreachable
	## without hover. Dropped on a phone rather than kept as two lines of prose
	## about gestures the device cannot make; the zoom slider beside them is
	## the only thing in this row a finger can use.
	if not _phone:
		## Both hints shrink with an ellipsis (2026-09-24): at full width they
		## were the other row holding the grid pane at 668 px.
		var mods := DccTheme.mono_label("⇧-click ranges · Ctrl-click adds", "text_faint", DccTheme.FS_TINY)
		for hint in [drop_hint, mods]:
			(hint as Label).clip_text = true
			(hint as Label).text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
			(hint as Label).size_flags_horizontal = Control.SIZE_EXPAND_FILL
		mods.tooltip_text = mods.text
		foot.add_child(drop_hint)
		foot.add_child(mods)
	else:
		## MS-1 S4.5 batch 5: the phone does not draw the hint, but it was built above for every class and only parented on the
		## desktop, so each phone build left one unparented `Label` alive for the session. A swap that rebuilds this window
		## per class change turned that into one per round trip (`_ms1swap_probe.gd --leg represent`, "orphan nodes equal trip 1's").
		drop_hint.free()
	foot.add_child(DccTheme.spacer())
	var zoom_label := DccTheme.mono_label("zoom", "text_faint", DccTheme.FS_TINY)
	zoom_label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	foot.add_child(zoom_label)
	var zoom := HSlider.new()
	zoom.min_value = 56
	zoom.max_value = 132
	zoom.step = 4
	zoom.value = _cell_px
	_zoom_slider = zoom
	zoom.custom_minimum_size = Vector2(96, 14)
	zoom.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	zoom.focus_mode = Control.FOCUS_NONE
	_style_slider(zoom)
	zoom.value_changed.connect(func(v: float): _cell_px = v; _refresh_grid())
	foot.add_child(zoom)
	## Ruling IC item 5: the phone's `-`/`+` (one 4 px step). `1.0`: `phone_present()` content-scales this window.
	DccWidgets.phone_step_buttons(zoom, Callable(), 1.0)

	if _phone:
		_phone_drop_strip = PhoneDropStrip.new()
		_phone_drop_strip.owner_window = self
		_phone_drop_strip.visible = false
		col.add_child(_phone_drop_strip)

	return wrap

## Rebuilds `strip` with one drop row per collection, as `_refresh_collections_rail` names them. Called at drag start,
## so a collection made a moment ago is offered.
func _fill_phone_drop_strip(strip: Control) -> void:
	for c in strip.get_children():
		strip.remove_child(c)
		c.queue_free()
	var colls: Array = _bridge.world_gen.as_collections() 		if _bridge.world_gen != null and _bridge.world_gen.has_method("as_collections") else []
	for c in colls:
		var btn := CollectionRow.new()
		btn.owner_window = self
		btn.coll_name = String(c["name"])
		btn.text = "+ %s" % btn.coll_name
		btn.focus_mode = Control.FOCUS_NONE
		btn.custom_minimum_size = Vector2(0, 44)
		strip.add_child(btn)

## The bottom band: library sync state and pack summary, plus an Esc hint on desktop. Two stacked clipped lines on a phone, where side by side they overflow.
func _build_status_line() -> Control:
	var wrap := PanelContainer.new()
	wrap.add_theme_stylebox_override("panel", DccTheme.panel("bg", {"top": 1}))
	## PH-12: two lines rather than one clipped one. Side by side the pair asks
	## for 401 dp of a 393 dp column, and clipping them both left the state half
	## reading `(` -- the width went to whichever expanded, and neither of them
	## is optional: one says whether the library is in sync, the other what pack
	## it is and how full.
	wrap.custom_minimum_size.y = H_STATUS * 2 if _phone else H_STATUS
	var pad := _pad(wrap, 16, 0, 16, 0)
	var row: BoxContainer = VBoxContainer.new() if _phone else HBoxContainer.new()
	row.add_theme_constant_override("separation", 22 if not _phone else 0)
	row.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	pad.add_child(row)
	_status_state = DccTheme.mono_label("", "text_faint", DccTheme.FS_TINY)
	_status_state.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	row.add_child(_status_state)
	_status_pack = DccTheme.mono_label("", "text_faint", DccTheme.FS_TINY)
	_status_pack.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	row.add_child(_status_pack)
	## Clipped as well as stacked: `phone_fit()`'s ellipsis pass reaches only
	## `Button`s, so a `Label` still reports its full natural width and a
	## `Window` cannot be narrower than its content's minimum.
	if _phone:
		_status_state.clip_text = true
		_status_pack.clip_text = true
	else:
		row.add_child(DccTheme.spacer())
	## PH-12: a phone has no Esc. Its way out is the Close chip in the window
	## bar and the Android back gesture (`DccShell::_notification`'s chain),
	## neither of which this hint names.
	if not _phone:
		var keys := DccTheme.mono_label("Esc close window", "text_faint", DccTheme.FS_TINY)
		keys.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		row.add_child(keys)
	_refresh_status_line()
	return wrap

## Shows whether the library has unapplied edits (`_dirty`) in accent, or that it is in sync with the map. `_dirty` is set by every mutation and cleared only by Apply to map.
func _refresh_status_line() -> void:
	if _status_state == null:
		return
	if _dirty:
		_status_state.text = "%s library edited — apply to map to use it" % DccIcons.SYMBOLS["on"]
		_status_state.add_theme_color_override("font_color", DccTheme.c("accent"))
	else:
		_status_state.text = "%s in sync with the map" % DccIcons.SYMBOLS["off"]
		_status_state.add_theme_color_override("font_color", DccTheme.c("text_faint"))

# ---------------------------------------------------------------------------
# Family / grid / selection
# ---------------------------------------------------------------------------

## Switches the grid to a family: updates rail highlight, clears collection and
## unassigned modes, selection, focus and preview index, re-renders grid and
## inspector, and on a phone navigates to the SLOTS pane. Also what `open()` calls.
func _select_family(key: String) -> void:
	_current_family = key
	_current_collection = ""
	_current_unassigned = false
	_current_pinned = ""
	_highlight_pinned_rows("")
	_highlight_collection_row("")
	_highlight_unassigned_row(false)
	for k in _rail_buttons:
		var parts: Dictionary = _rail_buttons[k]
		var on: bool = k == key
		var b: Button = parts["button"]
		b.add_theme_stylebox_override("normal",
			DccTheme.flat(DccTheme.c("accent_wash")) if on else DccTheme.empty())
		(parts["code"] as Label).add_theme_color_override("font_color",
			DccTheme.c("accent") if on else DccTheme.c("text_ghost"))
		(parts["name"] as Label).add_theme_color_override("font_color",
			DccTheme.c("text_bright") if on else DccTheme.c("text"))
	_selected.clear()
	_last_index = -1
	_focused_uid = ""
	_preview_index = 0
	_refresh_grid()
	_refresh_inspector()
	_refresh_import_button()
	## PH-12: picking a family in the FAMILIES pane is a navigation, not a
	## setting -- its whole result is the grid, which on a phone is the next
	## pane over. Also covers `open(family_key)`, so opening the window from
	## `Assets ▸ Icon families ▸` lands on the slots that entry names rather
	## than on the rail it was picked from.
	_show_phone_pane("slots")

## Title-cases an underscore id ("tree_conifer" to "Tree Conifer"). Only a fallback for a slot the live session does not report; the engine title is authoritative.
func _humanize(id: String) -> String:
	var parts := id.split("_")
	var out: Array[String] = []
	for p in parts:
		if p == "":
			continue
		out.append(p.substr(0, 1).to_upper() + p.substr(1))
	return " ".join(out)

## Every field `SEARCH_PLACEHOLDER` names, and nothing it does not name.
##
## `name` / `id` / `code` / `set` cost nothing: `as_family_slots()` returns the
## first, second and fourth per row and `_refresh_grid()` builds the third, so
## all four are already in hand by the time this is called. **`tags` are one
## `as_slot_summary()` call per slot**, which is why the cheap four are tested
## first and this returns before making it -- a query that matches a name never
## pays for a tag lookup, and the worst case is one call per slot in the
## *current family only*. That ceiling is the family's own slot count, and the
## largest in `FAMILIES` is `biomes` at 15; `_build_cell()` already runs an
## `as_thumbnail_png()` PNG decode per filled slot on the same keystroke, so
## this is not the expensive thing in the loop.
##
## **`file` is deliberately absent, and the placeholder stopped claiming it.**
## An item's name *is* its file name -- the Replace… path passes
## `path.get_file()` straight into `as_import_item` -- but reading one back
## needs `as_item_summary(uid, i)`, and that binding decodes the item's image to
## report `w`/`h`. Per keystroke, per item, that is a different order of cost
## from the five fields above, and making it searchable properly wants an
## engine binding that returns item names without decoding: a Rust change, which
## this file cannot make and should not pretend to have made.
##
## `query` is lowered here rather than by the caller so the contract lives with
## the comparison; an empty query matches everything, which is what makes the
## unfiltered grid the zero-cost path.
func _slot_matches(query: String, uid: String, id: String, slot_name: String,
		code: String, set_name: String) -> bool:
	var q := query.to_lower()
	if q == "":
		return true
	if slot_name.to_lower().find(q) >= 0 or id.to_lower().find(q) >= 0 \
			or code.to_lower().find(q) >= 0 \
			or (set_name != "" and set_name.to_lower().find(q) >= 0):
		return true
	## `set_name` is guarded above because the engine returns `""` for the
	## reference's own unnamed "Default" set (`slot.set.unwrap_or_default()`),
	## and `"".find(q)` on a non-empty `q` is -1 anyway -- but an empty *set*
	## must never read as a set that happens to match, which is the failure this
	## guard makes impossible rather than merely unlikely.
	var summary: Dictionary = _bridge.as_slot_summary(uid)
	if not bool(summary.get("ok", false)):
		return false
	for t in summary.get("tags", PackedStringArray()):
		if String(t).to_lower().find(q) >= 0:
			return true
	return false

## Rebuilds every tile for the current mode: Unassigned imports, a collection
## or a family (frozen ids, or live custom slots), applying search and sort, and
## writes the heading (`CODE · TITLE · n OF m FILLED`, plus `· k SHOWN` when
## filtered). Frees all old tiles first so no stale tile outlives its slot. Slot
## state is re-queried from the engine on every call, never cached across calls.
func _refresh_grid() -> void:
	for c in _grid.get_children():
		_grid.remove_child(c)
		c.queue_free()
	_cells.clear()
	if _add_pin_btn != null:
		## Ruling FP: the Pins category's own verb; a collection, Favourites or Unassigned view has no category to add into.
		_add_pin_btn.visible = _current_family == "pins" and not _current_unassigned and _current_collection == "" and _current_pinned == ""

	if _current_unassigned:
		_refresh_grid_unassigned()
		return

	if _current_collection != "":
		_refresh_grid_collection()
		return

	if _current_pinned != "":
		_fill_grid_from_uids(_pinned_uids(_current_pinned),
			"FAVOURITES" if _current_pinned == "favourites" else "RECENT")
		return

	var fam := _family_by_key(_current_family)
	if fam.is_empty():
		_grid_header.text = ""
		return

	# AS-08: real per-slot fill state from the live session, keyed by uid.
	_slot_state.clear()
	var server_slots: Array = _family_slots(_current_family)
	for s in server_slots:
		_slot_state[String(s["uid"])] = s

	var q := _search_text
	var entries: Array = []
	var is_custom := bool(fam.get("custom", false))
	if is_custom:
		# The custom family has no frozen id list (`fam["slots"]` is empty by
		# design -- see this file's own header note) -- its entries are
		# whatever custom slots the live session actually has.
		for i in server_slots.size():
			var s: Dictionary = server_slots[i]
			var slot_name := String(s["name"])
			var code := "%s-%02d" % [String(fam["code"]), i + 1]
			var uid := String(s["uid"])
			## The custom branch used to match name and code and **not** id,
			## where the frozen branch below matched all three -- one search
			## field with two different meanings depending on which rail row was
			## selected. `_slot_matches()` is now the single answer for both.
			if not _slot_matches(q, uid, String(s["id"]), slot_name, code,
					String(s.get("set", ""))):
				continue
			entries.append({"uid": uid, "id": String(s["id"]), "name": slot_name, "code": code})
	else:
		## **The engine owns these names, and this loop used to re-derive them.**
		##
		## `_humanize(id)` title-cases the underscore-split id, which agrees with
		## `cartalith_assets::slot_title()` for about half the frozen vocabulary
		## and quietly disagrees for the rest -- `mtn_pass` reads "Mtn Pass" where
		## the engine (and the reference) says "Mountain Pass", `lake_river` reads
		## "Lake River" against "Lake / River", `cold_desert` drops "/ Badlands".
		## `library.rs`'s own module doc calls those titles **functionally**
		## load-bearing, because `AssetValidator.run()`'s "Identical images"
		## warning renders `slot.name`; a grid captioned differently from the
		## warning that names the same slot is two names for one thing.
		##
		## `as_family_slots` already returns `name` per slot (it emits
		## `slot.name.as_str()`), and `_slot_state` above is keyed by the same uid
		## this loop builds -- so the engine's own title is one lookup away.
		## `_humanize` survives only as the fallback for a slot the live session
		## does not carry, which is also the only case `_slot_state` can miss.
		var ids: Array = fam["slots"]
		for i in ids.size():
			var id := String(ids[i])
			var code := "%s-%02d" % [String(fam["code"]), i + 1]
			var uid := "%s:%s" % [String(fam["key"]), id]
			var row: Dictionary = _slot_state.get(uid, {})
			var slot_name := String(row.get("name", ""))
			if slot_name == "":
				slot_name = _humanize(id)
			if not _slot_matches(q, uid, id, slot_name, code,
					String(row.get("set", ""))):
				continue
			entries.append({"uid": uid, "id": id, "name": slot_name, "code": code})
	if _sort_mode == 1:
		entries.sort_custom(func(a, b): return String(a["name"]) < String(b["name"]))
	_slot_order = entries

	for entry in entries:
		_grid.add_child(_build_cell(entry))

	var shown := entries.size()
	var total: int = server_slots.size() if is_custom else (fam["slots"] as Array).size()
	var filled := 0
	for s in server_slots:
		if bool(s.get("filled", false)):
			filled += 1
	## The canvas's own header line: `P · PLACES · 10 OF 12 FILLED`. A search
	## that narrows the grid appends what it narrowed to, rather than changing
	## the line's shape.
	_grid_header.text = "%s · %s · %d OF %d FILLED" % [
		String(fam["code"]), String(fam["title"]).to_upper(), filled, total]
	if shown != total:
		_grid_header.text += " · %d SHOWN" % shown
	_refresh_selection_visuals()

## AS-12's collection-mode grid: entries come straight from `as_collections()`'s
## member uid list rather than a family's frozen slot ids. Which family a uid
## belongs to is read back per-uid off `as_slot_summary` (a collection can mix
## uids from several families, unlike the family view), and reuses `_build_cell`
## unchanged -- a collection-mode entry has the same `{uid,id,name,code}` shape
## a family-mode one does. No search/sort/family-scoping here: a collection is
## already a hand-picked set, matching AS-12's own scope (a browse row, not a
## second filtering layer on top of one).
func _refresh_grid_collection() -> void:
	var members := PackedStringArray()
	var colls: Array = _bridge.world_gen.as_collections() \
		if _bridge.world_gen != null and _bridge.world_gen.has_method("as_collections") else []
	for c in colls:
		if String(c["name"]) == _current_collection:
			members = c["uids"]
			break
	_fill_grid_from_uids(members, _current_collection.to_upper())

## Fills the grid with the slots `members` names, in that order, skipping a
## uid the session does not know (a removed custom slot, or a pinned slot of
## a pack not open now). Shared by a collection (AS-12) and AP-9's pinned
## lists, whose entries have the same `{uid,id,name,code}` shape a family's
## do, so `_build_cell` is reused unchanged.
func _fill_grid_from_uids(members: PackedStringArray, title: String) -> void:
	_slot_state.clear()
	var entries: Array = []
	for uid in members:
		var summary: Dictionary = _bridge.as_slot_summary(uid)
		## A stale membership referencing a since-removed custom slot --
		## `AssetCollections`'s own doc comment (library.rs) names exactly
		## this case as the one real way membership can outlive its slot.
		if not bool(summary.get("ok", false)):
			continue
		var fam := _family_by_key(String(summary.get("family", "")))
		var item_count := int(summary.get("item_count", 0))
		_slot_state[String(uid)] = {
			"filled": item_count > 0,
			"item_count": item_count,
			"has_dupe": summary.get("has_dupe", false),
		}
		entries.append({
			"uid": String(uid),
			"id": String(summary.get("id", "")),
			"name": String(summary.get("name", "")),
			"code": "%s-%02d" % [String(fam.get("code", "?")), entries.size() + 1],
		})
	_slot_order = entries

	for entry in entries:
		_grid.add_child(_build_cell(entry))

	_grid_header.text = "%s · %d ITEM%s" % [
		title, entries.size(), "" if entries.size() == 1 else "S"]
	_refresh_selection_visuals()

## The canvas's tile: one bordered box holding a 76 px art band and, inside the
## same border under a hairline, a `code · name` caption. The caption used to
## float outside the tile, which is why the grid read as a scatter of squares
## with text under them rather than as a contact sheet.
func _build_cell(entry: Dictionary) -> Control:
	var uid := String(entry["uid"])
	var state: Dictionary = _slot_state.get(uid, {})
	var filled := bool(state.get("filled", false))
	var count := int(state.get("item_count", 0))

	var tile := PanelContainer.new()
	tile.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	tile.add_theme_stylebox_override("panel", _tile_box(false))
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 0)
	tile.add_child(col)

	var cell := SlotCell.new()
	cell.custom_minimum_size.y = _cell_px
	cell.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	cell.uid = uid
	cell.show_empty = not filled
	cell.variant_count = count
	cell.show_check = true
	cell.draw_border = false
	## On touch a quick drag of a tile is the grid scrolling (the shared touch scroll, `SlotCell._ready`) and a
	## long press lifts it (`SlotCell._drag_payload`, owner decision 2026-11-12, replacing bca53cb9's "no drag on touch").
	cell.draggable = true
	cell.owner_window = self
	if filled:
		var png: PackedByteArray = _bridge.as_thumbnail_png(uid, 0, 128)
		if png.size() > 0:
			var img := Image.new()
			if img.load_png_from_buffer(png) == OK:
				cell.thumb = ImageTexture.create_from_image(img)
	cell.gui_input.connect(_on_cell_input.bind(uid, cell))
	col.add_child(cell)
	col.add_child(_rule_soft())

	var cap_pad := _pad(col, 6, 4, 6, 4)
	var cap := HBoxContainer.new()
	cap.add_theme_constant_override("separation", 6)
	cap_pad.add_child(cap)
	cap.add_child(DccTheme.mono_label(String(entry["code"]), "text_ghost", DccTheme.FS_MICRO))
	var dupe_mark := " %s" % DccIcons.SYMBOLS["warn_tri"] if bool(state.get("has_dupe", false)) else ""
	var name_l := DccTheme.label("%s%s" % [String(entry["name"]), dupe_mark],
		"text" if filled else "text_ghost", DccTheme.FS_TINY)
	name_l.clip_text = true
	name_l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	cap.add_child(name_l)

	_cells[uid] = {"tile": tile, "cell": cell}
	return tile

## The canvas's selected tile is `border:1px solid accent` plus a 35%-accent
## outline one pixel out. A StyleBoxFlat shadow is the closest thing Godot has
## to `outline-offset`, and reads the same at this size -- but only over an
## opaque fill; on a transparent box the shadow shows *through* the tile and
## washes the caption strip accent.
static func _tile_box(selected: bool) -> StyleBoxFlat:
	var sb := DccTheme.outline("accent" if selected else "line", "bg")
	if selected:
		var halo := DccTheme.c("accent")
		halo.a = 0.35
		sb.shadow_color = halo
		sb.shadow_size = 2
	return sb

## Tile click handling: Shift extends a range from the last clicked tile, Ctrl/Meta
## toggles, a plain click selects only this tile; every click focuses it and resets
## the preview to variant 0. On a phone a tap outside select mode moves to the SLOT
## pane. Only the left button, only on press.
func _on_cell_input(ev: InputEvent, uid: String, cell: Control = null) -> void:
	## A tap: the left press on a pointer, the left release of a gesture that did not scroll on touch.
	if not DccWidgets.is_tap(ev, cell):
		return
	var index := -1
	for i in _slot_order.size():
		if String(_slot_order[i]["uid"]) == uid:
			index = i
			break
	if ev.shift_pressed and _last_index >= 0 and index >= 0:
		var lo: int = mini(_last_index, index)
		var hi: int = maxi(_last_index, index)
		_selected.clear()
		for i in range(lo, hi + 1):
			_selected[String(_slot_order[i]["uid"])] = true
	elif ev.ctrl_pressed or ev.meta_pressed:
		if _selected.has(uid):
			_selected.erase(uid)
		else:
			_selected[uid] = true
		_last_index = index
	else:
		_selected = {uid: true}
		_last_index = index
	_focused_uid = uid
	_preview_index = 0
	_note_recent(uid)   ## AP-9
	_refresh_selection_visuals()
	_refresh_inspector()
	_refresh_import_button()
	## PH-12: on the desktop composition the inspector is the column beside the
	## grid and a tap on a tile fills it in place. On a phone it is the pane
	## *behind* the grid, so the same tap has to move there or the tap appears
	## to do nothing at all. Not while batch-selecting: there the tap means
	## "add to the selection", and the verbs that act on it live in the grid's
	## own header band.
	if _phone and not _select_mode:
		_show_phone_pane("slot")

## PH-12. The grid, the collections rail and the inspector are all rebuilt from
## fresh nodes on every refresh, and a node built after `setup()`'s one-shot
## pass has never been through it. `DccShell.phone_fit()` is idempotent by
## meta-flag, so re-walking the whole window costs one visit per already-sized
## control and touches only what is new -- which is why this can be a blunt
## "fit everything again" rather than three careful subtree calls that would
## each have to know what their caller just replaced.
## **Deferred**: the callers are rebuild functions with early returns in the
## middle of them, so a direct call at the top would fit nodes about to be
## freed and one at the bottom would be skipped on exactly the paths that
## return early. One deferred pass runs after the rebuild, however it ended.
func _phone_refit() -> void:
	if _phone and _host != null:
		_do_phone_refit.call_deferred()

## The deferred body of `_phone_refit`: re-runs the idempotent `phone_fit` over the whole window. The validity guard is because it runs a frame late.
func _do_phone_refit() -> void:
	if _phone and _host != null and is_instance_valid(self):
		_host.phone_fit(self, 1.0)

## Repaints selection on every tile (state and border) from `_selected`, then updates the count and batch buttons; also queues a phone re-fit for freshly built nodes.
func _refresh_selection_visuals() -> void:
	_phone_refit()
	for uid in _cells:
		var parts: Dictionary = _cells[uid]
		var sel: bool = _selected.has(uid)
		var cell: SlotCell = parts["cell"]
		cell.selected = sel
		cell.queue_redraw()
		(parts["tile"] as PanelContainer).add_theme_stylebox_override("panel", _tile_box(sel))
	_update_select_count()

## Updates the heading count, the Select chip label and the batch-verb enable state from `_selected`.
func _update_select_count() -> void:
	if _select_count_label != null:
		_select_count_label.text = "%d SELECTED" % _selected.size()
		_select_count_label.add_theme_color_override("font_color",
			DccTheme.c("accent") if not _selected.is_empty() else DccTheme.c("text_ghost"))
	if _select_mode_btn != null:
		_select_mode_btn.text = "%s Select · %d" % [
			DccIcons.SYMBOLS["checked"] if _select_mode else DccIcons.SYMBOLS["unchecked"],
			_selected.size()]
	_refresh_batch_buttons()

## The five batch actions all need at least one selected uid; disabled
## (with a real reason) otherwise rather than silently doing nothing.
func _refresh_batch_buttons() -> void:
	var has_sel := not _selected.is_empty()
	for key in _batch_buttons:
		var b: Button = _batch_buttons[key]
		b.disabled = not has_sel
		b.tooltip_text = "" if has_sel else "Select at least one slot in the grid first."
	## AP-7: Fit all acts on the selection when there is one, so its chip's
	## state and tooltip follow the selection too.
	if _insp_refine != null and _focused_uid != "":
		_refresh_refine_verbs(int(_bridge.as_slot_summary(_focused_uid).get("item_count", 0)))

## The current multi-selection as a `PackedStringArray`, in dictionary order (not grid order). Callers needing grid order must use `_slot_order`.
func _selected_uids() -> PackedStringArray:
	var out := PackedStringArray()
	for uid in _selected.keys():
		out.append(String(uid))
	return out

## A minimal single-line text-input modal -- the reference's own `prompt()`
## has no Godot equivalent, so this is the reusable stand-in every batch
## handler below shares.
func _prompt_text(prompt_title: String, label_text: String, default_text: String,
		on_confirm: Callable) -> void:
	## Variant A: a question with a safe answer, so the safe answer is the
	## filled one and sits last. Nothing here is destructive, so the middle
	## slot is empty and `modal_choices()` draws two buttons.
	var card := DccWidgets.modal_card(self, prompt_title, DccWidgets.MODAL_CONFIRM, 360)
	DccWidgets.modal_prose(card["body"], label_text)
	var le := LineEdit.new()
	le.text = default_text
	le.select_all_on_focus = true
	DccWidgets.well(le)
	card["body"].add_child(le)
	DccWidgets.modal_choices(card, {
		"cancel": "Cancel",
		"safe": {"text": "OK", "on": func():
			var t := le.text.strip_edges()
			if t != "":
				on_confirm.call(t)},
	})
	## Enter inside the field is the same answer Enter anywhere else in the
	## card is -- `modal_choices()` handles the card-level `ui_accept`, and a
	## focused `LineEdit` consumes the key before it gets there, so the field
	## needs its own route to the same action.
	le.text_submitted.connect(func(_t: String):
		var d: Callable = card["dialog"].get_meta("dcc_modal_default", Callable())
		if d.is_valid():
			d.call())
	DccWidgets.modal_present(card, _host)
	le.grab_focus.call_deferred()

## Batch Tag…: prompts for comma-separated tags and applies them to the selection through `as_batch_tag`. Does nothing with no selection.
func _on_batch_tag() -> void:
	var uids := _selected_uids()
	if uids.is_empty():
		return
	_prompt_text("Tag %d asset(s)" % uids.size(), "Add tag(s) -- comma-separated:", "", func(t: String):
		var result: Dictionary = _bridge.as_batch_tag(uids, t)
		_dirty = true
		_host.set_status("hint", "tagged %d asset(s)" % int(result.get("tagged", 0)), "accent")
		_refresh_inspector()
		_refresh_status_line())

## Batch Collect…: prompts for a collection name (default "Fantasy Pack", the reference prompt's own) and adds the selection via `as_batch_collect`; refreshes the Collections rail.
func _on_batch_collect() -> void:
	var uids := _selected_uids()
	if uids.is_empty():
		return
	_prompt_text("Collect %d asset(s)" % uids.size(), "Add to collection:", "Fantasy Pack", func(t: String):
		_bridge.as_batch_collect(uids, t)
		_dirty = true
		_host.set_status("hint", "added %d asset(s) to \"%s\"" % [uids.size(), t], "accent")
		_refresh_collections_rail()
		_refresh_inspector()
		_refresh_status_line())

## Batch Rename…: `as_batch_rename` renames custom slots and, for frozen
## slots, their item variants (frozen slot names are engine constants). Uids can
## change, so the engine's `remap` is applied to focus and selection; skipping that
## would leave the inspector pointing at a uid that no longer exists.
func _on_batch_rename() -> void:
	var uids := _selected_uids()
	if uids.is_empty():
		return
	_prompt_text("Rename %d asset(s)" % uids.size(),
			"Rename pattern -- selected assets become \"Base_01\", \"Base_02\", …\n(custom slots are renamed; frozen slots rename their variants)", "Village",
			func(t: String):
		var result: Dictionary = _bridge.as_batch_rename(uids, t)
		_dirty = true
		_host.set_status("hint", "renamed %d asset(s)" % int(result.get("renamed", 0)), "accent")
		var remap: Dictionary = result.get("remap", {})
		if remap.has(_focused_uid):
			_focused_uid = String(remap[_focused_uid])
		_selected.clear()
		for old_uid in uids:
			var s := String(old_uid)
			_selected[String(remap.get(s, s))] = true
		_refresh_grid()
		_refresh_inspector()
		_refresh_status_line())

## Batch Duplicate: copies the selection into Custom/Duplicates through `as_batch_duplicate`. `_dirty` is raised only if something was made.
func _on_batch_duplicate() -> void:
	var uids := _selected_uids()
	if uids.is_empty():
		return
	var result: Dictionary = _bridge.as_batch_duplicate(uids)
	var made := int(result.get("made", 0))
	_dirty = _dirty or made > 0
	_host.set_status("hint",
		("duplicated %d asset(s) → Custom/Duplicates" % made) if made > 0 else "nothing to duplicate", "accent")
	_refresh_grid()
	_refresh_rail_counts()
	_refresh_status_line()

## Batch Delete behind a destructive confirm card that names the live selection
## count. Custom slots are removed; frozen slots are only emptied. Clears selection
## and focus afterwards. The Delete key routes here too, so there is one prompt.
func _on_batch_delete() -> void:
	var uids := _selected_uids()
	if uids.is_empty():
		return
	## Variant B. The count is `uids.size()` -- the live selection, the same
	## array the delete itself is handed -- so the button cannot name a number
	## the operation does not act on.
	var card := DccWidgets.modal_card(self, "Delete selection", DccWidgets.MODAL_DESTRUCTIVE)
	DccWidgets.modal_prose(card["body"],
		"Delete the images of the selected assets. This cannot be undone.")
	var stats := DccWidgets.modal_inset(card["body"], true)
	DccWidgets.modal_stat(stats, "selected", str(uids.size()))
	if _current_family != "":
		DccWidgets.modal_stat(stats, "family", _current_family)
	DccWidgets.modal_foot(card["body"],
		"custom slots are removed entirely; frozen slots are emptied, not removed")
	DccWidgets.modal_choices(card, {
		"cancel": "Cancel",
		"destructive": {"text": "Delete %d asset%s" % [uids.size(),
			"" if uids.size() == 1 else "s"], "on": func():
			var result: Dictionary = _bridge.as_batch_delete(uids)
			_dirty = true
			_host.set_status("hint",
				"deleted %d asset(s)" % int(result.get("deleted", 0)), "accent")
			_selected.clear()
			_focused_uid = ""
			_refresh_grid()
			_refresh_inspector()
			_refresh_rail_counts()
			_refresh_collections_rail()
			_refresh_status_line()},
	})
	DccWidgets.modal_present(card, _host)

## Delete / Backspace on the grid selection (`GUI_GAP_REGISTER.md` §31's last
## open item -- MN-09 recorded that "the Asset Library window has no key
## handling at all", which is why the Assets ▸ Batch ▸ Delete row lost the
## accelerator glyph it used to print).
##
## **Routed through `_on_batch_delete` rather than deleting.** This is a
## destructive batch operation with no undo, so the key does exactly what the
## button does -- it raises the same confirmation, with the same count and the
## same "custom slots are removed entirely, frozen slots are emptied" wording.
## A second, key-only prompt would be a second place for that wording to drift.
##
## Two guards, both of them the ones `app.gd`'s own `_unhandled_key_input`
## found it needed:
##
##   - **A focused text field wins.** Backspace inside a `LineEdit` means
##     "delete a character", never "delete eleven assets", and
##     `_unhandled_key_input` still fires for a focused text field on some
##     platforms. That covers the rename prompt, the tag field and the
##     pack-metadata fields, none of which is ever a delete.
##   - **An empty selection says so.** Returning silently would make the key
##     look dead on exactly the press that teaches a user it exists.
##
## `_unhandled_key_input` on this node rather than on `DccApp`: this is a
## `Window`, so it is its own `Viewport`, and the key arrives here only while
## the library has focus -- which is also why no "is the library open?" check
## is needed, and why the slicer modal (its own `Window`) does not steal it.
func _unhandled_key_input(event: InputEvent) -> void:
	if not (event is InputEventKey and event.pressed):
		return
	if event.keycode != KEY_DELETE and event.keycode != KEY_BACKSPACE:
		return
	var typing := get_viewport().gui_get_focus_owner()
	if typing is LineEdit or typing is TextEdit or typing is SpinBox:
		return
	get_viewport().set_input_as_handled()
	if _selected.is_empty():
		_host.set_status("hint", "select at least one slot to delete", "text_ghost")
		return
	_on_batch_delete()

# ---------------------------------------------------------------------------
# Slot inspector
#
# Built once, refreshed in place. The previous version rebuilt every child on
# every selection change, which is why the pack-metadata fields needed a
# has_focus() guard to survive being typed into.
# ---------------------------------------------------------------------------

## The right column, built once and refreshed in place by `_refresh_inspector`
## (rebuilding it per selection would clobber the pack-metadata fields mid-typing):
## preview and file line, Scale/Pan/Fit/Reset/Replace/+Variant, preview background,
## fixed-anchor chips, tags, the VARIANTS strip, pack metadata and the Validate /
## Clear library foot. Scale bounds 5..600 are the reference's `#alScale`; the
## pan bound of +-2048 px is a labelled judgement.
func _build_inspector() -> Control:
	var wrap := PanelContainer.new()
	if _phone:
		wrap.size_flags_vertical = Control.SIZE_EXPAND_FILL
	else:
		wrap.custom_minimum_size.x = W_INSPECTOR
	wrap.add_theme_stylebox_override("panel", DccTheme.panel("bg"))
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 0)
	wrap.add_child(col)

	var band := _band(col, 14)
	_insp_head = DccTheme.mono_label("", "text_dim", DccTheme.FS_MICRO, 2, true)
	_insp_head.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	_insp_head.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	band.add_child(_insp_head)
	## AP-9: the star, borderless at the head band's right, a plain button
	## that the window's phone pass (`phone_fit(…, 1.0)`) floors to 44 dp.
	## It avoided `_text_button` because that helper then took the factory's
	## floor of `44 * phone_scale()` in this content-scaled window, a 115 dp
	## square that tripled the band's height. Corrected 2026-10-19: the cause
	## was the scale applied twice (factory, then the window's content scale),
	## not the pass flooring again; `_text_button` now floors in window units.
	_insp_star = Button.new()
	_insp_star.text = "☆"
	_insp_star.flat = true
	_insp_star.focus_mode = Control.FOCUS_NONE
	_insp_star.custom_minimum_size = Vector2(24, 24)
	_insp_star.add_theme_font_size_override("font_size", DccTheme.FS_SMALL)
	_insp_star.pressed.connect(_on_toggle_favourite)
	_insp_star.visible = false
	band.add_child(_insp_star)

	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	col.add_child(scroll)
	var body := VBoxContainer.new()
	body.add_theme_constant_override("separation", 0)
	body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(body)

	var empty_pad := _pad(body, 14, 14, 14, 14)
	_insp_empty = DccTheme.label("Select a slot to inspect it.", "text_ghost", DccTheme.FS_SMALL)
	_insp_empty.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	## An autowrapping Label with no minimum width reports a minimum *height*
	## computed at one character per line, which is how the slicer modal ended
	## up 1700 px tall on its first run. Every autowrap label in this file
	## carries an explicit width for that reason -- 52 rather than 28 off the
	## column, because a `ScrollContainer` folds its own scrollbar width into
	## the minimum it hands upwards, and 28 pushed the whole inspector 24 px
	## past the canvas's 330.
	_insp_empty.custom_minimum_size.x = W_INSPECTOR - 52
	empty_pad.add_child(_insp_empty)

	_insp_detail = VBoxContainer.new()
	_insp_detail.add_theme_constant_override("separation", 0)
	_insp_detail.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	body.add_child(_insp_detail)

	# -- preview + file readout (canvas: 150 px on a 12 px checkerboard) -------
	var prev_pad := _pad(_insp_detail, 14, 14, 14, 10)
	var prev_col := VBoxContainer.new()
	prev_col.add_theme_constant_override("separation", 7)
	prev_pad.add_child(prev_col)
	_insp_preview = SlotCell.new()
	_insp_preview.custom_minimum_size.y = 150
	_insp_preview.checker_px = 12.0
	_insp_preview.checker_under_art = true
	_insp_preview.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	prev_col.add_child(_insp_preview)
	_insp_file = DccTheme.mono_label("", "text_faint", DccTheme.FS_TINY)
	_insp_file.clip_text = true
	prev_col.add_child(_insp_file)

	# -- Scale / Fit / Reset / Replace / +Variant / bg / anchor / tags ---------
	var rows_pad := _pad(_insp_detail, 14, 0, 14, 12)
	var rows := VBoxContainer.new()
	rows.add_theme_constant_override("separation", 9)
	rows_pad.add_child(rows)

	## Ruling FP: a pin's name and colour. Built hidden; `_refresh_inspector` shows it for a slot of the Pins set. The picture is
	## replaced with the ordinary Replace…, and a pin already placed in a world keeps the copy that world saved.
	_insp_pin_box = VBoxContainer.new()
	_insp_pin_box.name = "PinSection"
	_insp_pin_box.add_theme_constant_override("separation", 9)
	_insp_pin_box.visible = false
	rows.add_child(_insp_pin_box)
	var pin_name_row := _insp_row(_insp_pin_box, "Pin name")
	_insp_pin_name = LineEdit.new()
	_insp_pin_name.name = "PinName"
	_insp_pin_name.max_length = 40
	_insp_pin_name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	DccWidgets.well(_insp_pin_name)
	pin_name_row.add_child(_insp_pin_name)
	var pin_color_row := _insp_row(_insp_pin_box, "Colour")
	_insp_pin_color = ColorPickerButton.new()
	_insp_pin_color.name = "PinColour"
	_insp_pin_color.edit_alpha = false
	_insp_pin_color.custom_minimum_size = Vector2(88, 28)
	_insp_pin_color.tooltip_text = "The pin's category colour: its frame in the palette, and its disc in the Circles marker style."
	pin_color_row.add_child(_insp_pin_color)
	_insp_pin_apply = _text_button(_insp_pin_box, "Apply name and colour", func(): _on_pin_apply())
	_insp_pin_apply.name = "PinApply"
	_insp_pin_apply.tooltip_text = "Pins already placed in a world keep the name, colour and picture that world saved; new pins use these."

	## Reference bounds (`#alScale`, line 27277): 5..600 -> 0.05x..6.00x.
	var scale_row := _insp_row(rows, "Scale")
	_insp_scale = HSlider.new()
	_insp_scale.min_value = 5
	_insp_scale.max_value = 600
	_insp_scale.step = 1
	_insp_scale.value = 100
	_insp_scale.focus_mode = Control.FOCUS_NONE
	_insp_scale.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_insp_scale.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_insp_scale.custom_minimum_size.y = 14
	_style_slider(_insp_scale)
	_insp_scale.value_changed.connect(func(_v): _on_insp_transform_changed())
	scale_row.add_child(_insp_scale)
	## Ruling IC item 5: the phone's `-`/`+` (one 0.01x step). `1.0`: `phone_present()` content-scales this window.
	DccWidgets.phone_step_buttons(_insp_scale, Callable(), 1.0)
	_insp_scale_readout = DccTheme.mono_label("—", "text", DccTheme.FS_TINY)
	_insp_scale_readout.custom_minimum_size.x = 38
	_insp_scale_readout.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	_insp_scale_readout.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	scale_row.add_child(_insp_scale_readout)

	## `ImageEditor`'s drag-to-pan (line 27231-27237) has no headless-friendly
	## equivalent in this shell's control set, so pan is exposed as two direct
	## SpinBoxes instead -- same value (`item.t.panX`/`panY`, output-px units),
	## a smaller control than a drag surface and no screen-space conversion to
	## get subtly wrong.
	var pan_row := _insp_row(rows, "Pan")
	var pan_box := HBoxContainer.new()
	pan_box.add_theme_constant_override("separation", 6)
	pan_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	pan_row.add_child(pan_box)
	_insp_pan_x = SpinBox.new()
	_insp_pan_y = SpinBox.new()
	for sb in [_insp_pan_x, _insp_pan_y]:
		sb.min_value = -2048
		sb.max_value = 2048
		sb.step = 1
		sb.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		_well(sb.get_line_edit(), 8, 3)
		sb.value_changed.connect(func(_v): _on_insp_transform_changed())
		pan_box.add_child(sb)

	var btn_row := HBoxContainer.new()
	btn_row.add_theme_constant_override("separation", 5)
	rows.add_child(btn_row)
	_insp_fit_btn = _chip(btn_row, "Fit", func(): _on_insp_fit_or_reset(true))
	_insp_fit_btn.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
	_insp_fit_btn.tooltip_text = "Reset the transform, then re-fit to the slot's anchor (fitToBottom for base-anchored families)."
	_insp_reset_btn = _chip(btn_row, "Reset", func(): _on_insp_fit_or_reset(false))
	_insp_reset_btn.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
	_insp_reset_btn.tooltip_text = "Reset scale to 1.00x and pan to (0, 0)."
	_insp_replace_btn = _chip(btn_row, "Replace…", func(): _on_import_image(true))
	_insp_replace_btn.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
	_insp_move_btn = _chip(btn_row, "Move to…", _on_move_to_pressed)
	_insp_move_btn.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
	_insp_variant_btn = _chip(btn_row, "%s Variant" % DccIcons.SYMBOLS["add"],
		func(): _on_import_image(false), true)
	_insp_variant_btn.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
	_insp_variant_btn.tooltip_text = "Import another image into this slot. Variants are chosen by weight when the map is drawn -- there is no \"active\" one."

	var bg_row := _insp_row(rows, "Preview bg")
	var sw_box := HBoxContainer.new()
	sw_box.add_theme_constant_override("separation", 5)
	bg_row.add_child(sw_box)
	for i in PREVIEW_SWATCHES.size():
		var swatch: Dictionary = PREVIEW_SWATCHES[i]
		var sw := SlotCell.new()
		sw.custom_minimum_size = Vector2(SZ_SWATCH, SZ_SWATCH)
		sw.checker_px = 8.0
		sw.bg_mode = String(swatch["mode"])
		sw.bg_color = swatch["color"]
		sw.tooltip_text = String(swatch["label"])
		sw.selected = String(swatch["mode"]) == _preview_bg
		var idx := i
		sw.gui_input.connect(func(ev: InputEvent):
			if DccWidgets.is_tap(ev, sw):
				_pick_preview_bg(idx))
		sw_box.add_child(sw)
		_insp_swatches.append(sw)

	var anchor_row := _insp_row(rows, "Anchor")
	var anchor_box := HBoxContainer.new()
	anchor_box.add_theme_constant_override("separation", 2)
	anchor_row.add_child(anchor_box)
	## AS-15: the canvas draws this as an editable three-way (top/centre/base).
	## `Family` fixes the anchor for every slot in it, so the real one is lit and
	## the other two are disabled with that reason rather than being drawn as
	## choices. The labels are the engine's own three values, not the canvas's --
	## `Family::anchor` is `none` (a tiled texture, anchored nowhere), `center`
	## or `bottom`, and there is no "top" for a label to be honest about.
	for entry in [["tiled", "none"], ["centre", "center"], ["base", "bottom"]]:
		var chip := _segment(anchor_box, String(entry[0]), Callable())
		chip.disabled = true
		## The per-family reason is written in `_refresh_inspector` below; this
		## is the one it carries before anything is selected, so the row never
		## renders as three greyed chips with nothing to say (2026-08-25 sweep).
		## Backed by `cartalith-assets::Family`.
		chip.tooltip_text = "Anchor is fixed by the family, not a per-slot setting. Select a slot to see which of the three its family uses."
		_insp_anchor_chips[String(entry[1])] = chip

	var tag_row := _insp_row(rows, "Tags")
	_insp_tags = HFlowContainer.new()
	_insp_tags.add_theme_constant_override("h_separation", 4)
	_insp_tags.add_theme_constant_override("v_separation", 4)
	_insp_tags.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	tag_row.add_child(_insp_tags)

	_insp_note = DccTheme.label("", "text_ghost", DccTheme.FS_MICRO)
	_insp_note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_insp_note.custom_minimum_size.x = W_INSPECTOR - 52
	rows.add_child(_insp_note)

	# -- REFINE (AP-4 seam rows; AP-7 verbs) ------------------------------------
	_insp_refine = VBoxContainer.new()
	_insp_refine.add_theme_constant_override("separation", 0)
	_insp_detail.add_child(_insp_refine)
	_insp_refine.add_child(_rule_soft())
	var ref_pad := _pad(_insp_refine, 14, 11, 14, 11)
	var ref_col := VBoxContainer.new()
	ref_col.add_theme_constant_override("separation", 7)
	ref_pad.add_child(ref_col)
	var ref_head := DccTheme.mono_label("REFINE", "text_ghost", DccTheme.FS_MICRO, 1)
	ref_head.tooltip_text = "Tools that fix the art itself. Each writes a new variant and leaves the original as it was."
	ref_head.mouse_filter = Control.MOUSE_FILTER_STOP
	ref_col.add_child(ref_head)
	var seam_box := VBoxContainer.new()
	seam_box.add_theme_constant_override("separation", 7)
	ref_col.add_child(seam_box)
	_insp_seam_box = seam_box
	_insp_seam_label = DccTheme.label("", "text_dim", DccTheme.FS_MICRO)
	_insp_seam_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_insp_seam_label.custom_minimum_size.x = W_INSPECTOR - 52
	seam_box.add_child(_insp_seam_label)
	var seam_row := HBoxContainer.new()
	seam_row.add_theme_constant_override("separation", 5)
	seam_box.add_child(seam_row)
	_insp_seam_btn = _chip(seam_row, "Make seamless", func(): _on_make_seamless())
	_insp_seam_btn.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
	## AP-7: the verbs wrap rather than hold the inspector open (an
	## `HFlowContainer`, like the tag chips above).
	var verbs := HFlowContainer.new()
	verbs.add_theme_constant_override("h_separation", 5)
	verbs.add_theme_constant_override("v_separation", 5)
	verbs.custom_minimum_size.x = W_INSPECTOR - 52
	ref_col.add_child(verbs)
	for v in REFINE_VERBS:
		var key := String(v[0])
		var b := _chip(verbs, String(v[1]), func(): _on_refine_verb(key))
		b.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
		_refine_btns[key] = b
	_insp_refine_note = DccTheme.label("", "text_dim", DccTheme.FS_MICRO)
	_insp_refine_note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_insp_refine_note.custom_minimum_size.x = W_INSPECTOR - 52
	_insp_refine_note.visible = false
	ref_col.add_child(_insp_refine_note)
	var undo_row := HBoxContainer.new()
	ref_col.add_child(undo_row)
	_insp_refine_undo_btn = _chip(undo_row, "Undo", func(): _on_refine_undo())
	_insp_refine_undo_btn.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
	_insp_refine_undo_btn.visible = false
	# AP-10 (Ruling CR): line-art conversion, for sprite families. It keeps
	# its own Convert / Undo pair (`shell/lineart_refine.gd`).
	_lineart = preload("res://shell/lineart_refine.gd").new()
	_lineart.build(ref_col, self)

	# -- VARIANTS -------------------------------------------------------------
	_insp_detail.add_child(_rule_soft())
	var var_pad := _pad(_insp_detail, 14, 11, 14, 11)
	var var_col := VBoxContainer.new()
	var_col.add_theme_constant_override("separation", 8)
	var_pad.add_child(var_col)
	_insp_variants_head = DccTheme.mono_label("VARIANTS", "text_ghost", DccTheme.FS_MICRO, 1)
	_insp_variants_head.tooltip_text = "The map picks a variant by weight, so this strip selects which one the preview above shows -- not which one the map draws."
	_insp_variants_head.mouse_filter = Control.MOUSE_FILTER_STOP
	var_col.add_child(_insp_variants_head)
	_insp_variants = HBoxContainer.new()
	_insp_variants.add_theme_constant_override("separation", 8)
	var_col.add_child(_insp_variants)

	# -- PACK METADATA (built once; never rebuilt under the caret) ------------
	body.add_child(_rule_soft())
	var pack_pad := _pad(body, 14, 11, 14, 11)
	var pack_col := VBoxContainer.new()
	pack_col.add_theme_constant_override("separation", 7)
	pack_pad.add_child(pack_col)
	pack_col.add_child(DccTheme.mono_label("PACK METADATA", "text_ghost", DccTheme.FS_MICRO, 1))
	_pack_name_field = _pack_field(pack_col, "name")
	_pack_author_field = _pack_field(pack_col, "author")
	_pack_license_field = _pack_field(pack_col, "license")

	# -- foot -----------------------------------------------------------------
	col.add_child(DccTheme.rule())
	var foot_pad := _pad(col, 14, 9, 14, 9)
	var foot := HBoxContainer.new()
	foot.add_theme_constant_override("separation", 6)
	foot_pad.add_child(foot)
	_validate_btn = _chip(foot, "Validate", func(): _on_validate(), false, 0, 6)
	_validate_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_validate_btn.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
	## AP-2: the pack report, a superset of Validate (its warnings first,
	## verbatim) with a Show per row that names a slot.
	var report_btn := _chip(foot, "Report", func(): _on_report(), false, 0, 6)
	report_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	report_btn.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
	report_btn.tooltip_text = "The pack report: Validate's warnings plus what the art itself shows (blank, opaque, undersized or non-square images, ground tiles that do not wrap, duplicates, colour conversions, a blank licence) and which slots the map never draws (the parchment texture). Read-only."
	_clear_btn = _chip(foot, "Clear library…", func(): _on_clear_library(), false, 0, 6)
	_clear_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_clear_btn.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
	_clear_btn.add_theme_color_override("font_color", DccTheme.c("text_dim"))

	_refresh_inspector()
	return wrap

## One labelled pack-metadata text row. Commits through `_commit_pack_info` on Enter and on focus loss, so a half-typed value is never written mid-keystroke.
func _pack_field(parent: Control, label_text: String) -> LineEdit:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 10)
	var l := DccTheme.mono_label(label_text, "text_faint", DccTheme.FS_TINY)
	l.custom_minimum_size.x = 52
	l.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	row.add_child(l)
	var le := LineEdit.new()
	le.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_well(le, 8, 3)
	le.text_submitted.connect(func(_t: String): _commit_pack_info())
	le.focus_exited.connect(func(): _commit_pack_info())
	row.add_child(le)
	parent.add_child(row)
	return le

## Applies swatch `index` of `PREVIEW_SWATCHES` to the inspector preview and the swatch row highlight. Display only; nothing is stored in the library.
func _pick_preview_bg(index: int) -> void:
	var swatch: Dictionary = PREVIEW_SWATCHES[index]
	_preview_bg = String(swatch["mode"])
	_preview_color = swatch["color"]
	for i in _insp_swatches.size():
		var sw: SlotCell = _insp_swatches[i]
		sw.selected = i == index
		sw.queue_redraw()
	_insp_preview.bg_mode = _preview_bg
	_insp_preview.bg_color = _preview_color
	_insp_preview.queue_redraw()

## Fills the inspector in place from the focused uid. With no focus it shows the
## empty state; if the engine no longer has the slot ("SLOT GONE", e.g. after a
## batch edit) it says so. Otherwise it refreshes preview, file line, transform
## controls (guarded by `_insp_syncing` so setting `.value` cannot trigger a write
## back), anchor chips, tags, the variants strip and the pack fields. Controls that
## need art are disabled when the slot is empty. Reads only; never mutates.
func _refresh_inspector() -> void:
	if _insp_detail == null:
		return
	_phone_refit()   ## PH-12 -- see `_phone_refit()`.
	_refresh_star()   ## AP-9
	if _focused_uid == "":
		_insp_head.text = "NO SLOT SELECTED"
		_insp_empty.visible = true
		_insp_detail.visible = false
		return

	# AS-07: real slot/item/pack queries -- `as_slot_summary` is the source of
	# truth (it also confirms the slot still exists, e.g. after a batch
	# delete/rename elsewhere).
	var summary: Dictionary = _bridge.as_slot_summary(_focused_uid)
	if not bool(summary.get("ok", false)):
		_insp_head.text = "SLOT GONE"
		_insp_empty.text = "This slot no longer exists in the live session (removed by a batch edit)."
		_insp_empty.visible = true
		_insp_detail.visible = false
		return
	_insp_empty.visible = false
	_insp_detail.visible = true

	var fam_key := String(summary.get("family", ""))
	var fam := _family_by_key(fam_key)
	var entry: Dictionary = {}
	for e in _slot_order:
		if String(e["uid"]) == _focused_uid:
			entry = e
			break
	var code := String(entry.get("code", "—"))
	var slot_name := String(summary.get("name", ""))
	var item_count := int(summary.get("item_count", 0))
	_insp_head.text = "%s · %s" % [code, slot_name.to_upper()]
	_preview_index = clampi(_preview_index, 0, maxi(item_count - 1, 0))
	## Ruling FP: the Pin section for a slot of the Pins set.
	var is_pin := fam_key == "custom" and String(summary.get("set", "")) == PINS_SET
	_insp_pin_box.visible = is_pin
	if is_pin:
		_insp_pin_name.text = slot_name
		var mc := String(summary.get("meta_color", ""))
		_insp_pin_color.color = Color.html(mc) if mc != "" else Color.html("#8a8f98")
		_insp_pin_apply.disabled = item_count == 0

	# -- preview + file readout ----------------------------------------------
	_insp_preview.bg_mode = _preview_bg
	_insp_preview.bg_color = _preview_color
	_insp_preview.thumb = null
	if item_count > 0:
		var preview_png: PackedByteArray = _bridge.as_thumbnail_png(_focused_uid, _preview_index, 256)
		if preview_png.size() > 0:
			var pimg := Image.new()
			if pimg.load_png_from_buffer(preview_png) == OK:
				_insp_preview.thumb = ImageTexture.create_from_image(pimg)
	_insp_preview.show_empty = item_count == 0
	_insp_preview.queue_redraw()

	var bake_note := "%d px %s" % [int(fam.get("size", 0)),
		"opaque, seamless tile" if bool(fam.get("texture", false)) else "RGBA, straight alpha"]
	## Setting .value below fires value_changed on every one of these controls;
	## _on_insp_transform_changed reads _insp_syncing and no-ops while it's up,
	## so a refresh never turns into a spurious as_set_item_transform write.
	_insp_syncing = true
	if item_count > 0:
		var item: Dictionary = _bridge.as_item_summary(_focused_uid, _preview_index)
		if bool(item.get("ok", false)):
			## The canvas's line is `capital-star.png · 512 × 512 · PNG · 84 KB`.
			## The engine reports no stored byte size (`as_item_summary` carries
			## name/transform/decoded size/hash and nothing else), so the last
			## field is dropped rather than invented; the rest is real.
			_insp_file.text = "%s · %d × %d · PNG" % [
				String(item.get("name", "")), int(item.get("w", 0)), int(item.get("h", 0))]
			var pan_x := float(item.get("pan_x", 0.0))
			var pan_y := float(item.get("pan_y", 0.0))
			_insp_file.tooltip_text = "Bakes to %s · pan (%.0f, %.0f) · content hash %s" % [
				bake_note, pan_x, pan_y, String(item.get("hash", "—"))]
			var pct := float(item.get("scale", 1.0)) * 100.0
			_insp_scale.value = clampf(pct, _insp_scale.min_value, _insp_scale.max_value)
			_insp_scale_readout.text = "%d%%" % int(roundf(pct))
			_insp_pan_x.value = clampf(pan_x, _insp_pan_x.min_value, _insp_pan_x.max_value)
			_insp_pan_y.value = clampf(pan_y, _insp_pan_y.min_value, _insp_pan_y.max_value)
		else:
			_insp_file.text = "—"
			_insp_scale_readout.text = "—"
	else:
		_insp_file.text = "no art in this slot"
		_insp_file.tooltip_text = "Bakes to %s once an image lands here." % bake_note
		_insp_scale.value = 100
		_insp_scale_readout.text = "—"
		_insp_pan_x.value = 0
		_insp_pan_y.value = 0
	_insp_syncing = false

	_insp_scale.editable = item_count > 0
	_insp_pan_x.editable = item_count > 0
	_insp_pan_y.editable = item_count > 0
	_insp_fit_btn.disabled = item_count == 0
	_insp_reset_btn.disabled = item_count == 0

	## Move to…: enabled only when the engine names at least one slot the previewed variant may go to, with
	## the reason in the tooltip otherwise (nothing to move, or a pin, which is edited in its own section).
	var move_n: int = (_bridge.as_move_targets(_focused_uid, _preview_index) as Array).size() if item_count > 0 else 0
	_insp_move_btn.disabled = move_n == 0
	_insp_move_btn.tooltip_text = "Move this variant into another slot of its kind (%d to choose from). A ground candidate moves into a ground slot." % move_n 		if move_n > 0 else ("Nothing to move yet." if item_count == 0 else "No other slot takes this variant (a pin's picture is changed in the Pin section).")
	_insp_replace_btn.disabled = item_count == 0
	_insp_replace_btn.tooltip_text = "Nothing to replace yet -- use + Variant to add the first image." \
		if item_count == 0 else "Import a PNG and drop the slot's current first variant."

	# -- anchor (AS-15) -------------------------------------------------------
	var real_anchor := String(fam.get("anchor", "center"))
	for key in _insp_anchor_chips:
		var chip: Button = _insp_anchor_chips[key]
		var on: bool = key == real_anchor
		_set_segment_on(chip, on)
		## Backed by `cartalith-assets::Family`.
		chip.tooltip_text = "Anchor is fixed by the family, not a per-slot setting -- %s is %s." % [
			String(fam.get("title", fam_key)), real_anchor]

	# -- tags -----------------------------------------------------------------
	for c in _insp_tags.get_children():
		_insp_tags.remove_child(c)
		c.queue_free()
	var tags: PackedStringArray = summary.get("tags", PackedStringArray())
	for t in tags:
		var tc := _segment(_insp_tags, String(t), Callable())
		tc.disabled = true
		## Backed by `as_batch_tag`.
		tc.tooltip_text = "Tags are added in batch; removing one is not available yet."
	var add_tag := _segment(_insp_tags, DccIcons.SYMBOLS["add"], func(): _on_tag_focused())
	## Backed by `as_batch_tag` on the focused slot.
	add_tag.tooltip_text = "Add tag(s) to this slot."

	_refresh_refine(fam, item_count)

	# -- disclosure note ------------------------------------------------------
	if item_count == 0:
		_insp_note.text = "No art stored yet — + Variant, or Import image… in the rail foot, lands one here."
	elif item_count > 1:
		_insp_note.text = "%d variants stored; the map picks one by weight. The preview shows variant %d." % [
			item_count, _preview_index + 1]
	else:
		_insp_note.text = ""
	_insp_note.visible = _insp_note.text != ""

	# -- variants strip -------------------------------------------------------
	_insp_variants_head.text = "VARIANTS · %d" % item_count
	for c in _insp_variants.get_children():
		_insp_variants.remove_child(c)
		c.queue_free()
	for i in item_count:
		var vc := SlotCell.new()
		vc.custom_minimum_size = Vector2(SZ_VARIANT, SZ_VARIANT)
		vc.checker_px = 8.0
		vc.selected = i == _preview_index
		var vpng: PackedByteArray = _bridge.as_thumbnail_png(_focused_uid, i, 96)
		if vpng.size() > 0:
			var vimg := Image.new()
			if vimg.load_png_from_buffer(vpng) == OK:
				vc.thumb = ImageTexture.create_from_image(vimg)
		var idx := i
		vc.tooltip_text = "Show variant %d in the preview above." % (i + 1)
		vc.gui_input.connect(func(ev: InputEvent):
			if DccWidgets.is_tap(ev, vc):
				_preview_index = idx
				_refresh_inspector())
		_insp_variants.add_child(vc)

	_refresh_pack_info_fields(_bridge.as_pack_info())

## AP-4/AP-7/AP-10: the REFINE section for the focused slot's previewed
## variant. The seam rows show for ground tiles only: `as_seam_check`'s
## numbers (8-bit RGB levels: the mean difference across the wrap edges
## against the same across the centre lines, AP-2's measure on the bake) with
## Make seamless enabled only on a seam. The AP-7 verb chips show for every
## family, each enabled per `as_refine_verbs` (the family rules) and disabled
## with its reason in the tooltip otherwise; with no art in the slot every
## verb is disabled. AP-10's line-art block (`shell/lineart_refine.gd`)
## refreshes itself and shows for sprite families only.
func _refresh_refine(fam: Dictionary, item_count: int) -> void:
	if _insp_refine == null:
		return
	var tex := bool(fam.get("texture", false))
	_insp_refine.visible = _focused_uid != ""
	if _lineart != null:
		_lineart.refresh(_focused_uid, _preview_index, fam, item_count)
	if _refine_note_uid != _focused_uid:
		_insp_refine_note.visible = false
	if not _refine_undo.is_empty() and String(_refine_undo.get("kind", "")) == "variant" \
			and String(_refine_undo.get("uid", "")) == _focused_uid \
			and int(_refine_undo.get("index", -1)) >= item_count:
		_refine_undo = {}
	_insp_refine_undo_btn.visible = not _refine_undo.is_empty()
	if not _refine_undo.is_empty():
		_insp_refine_undo_btn.text = "Undo %s" % String(_refine_undo.get("what", ""))
		_insp_refine_undo_btn.tooltip_text = ("Put back the placements Fit all changed. No pixel was changed." if String(_refine_undo.get("kind", "")) == "fit"
			else "Remove the variant just made. The original was never changed.")
	_refresh_refine_verbs(item_count)
	_insp_seam_box.visible = tex
	if not tex:
		return
	if item_count == 0:
		_insp_seam_label.text = "Seam — no art in this slot yet."
		_insp_seam_btn.disabled = true
		_insp_seam_btn.tooltip_text = "Nothing to make seamless: this slot has no image."
		return
	var sc: Dictionary = _bridge.as_seam_check(_focused_uid, _preview_index)
	if not bool(sc.get("ok", false)):
		_insp_seam_label.text = "Seam — not measured: %s." % String(sc.get("error", "unknown error"))
		_insp_seam_btn.disabled = true
		_insp_seam_btn.tooltip_text = "The seam could not be measured, so there is nothing to fix from here."
		return
	var edge := float(sc["edge"])
	var interior := float(sc["interior"])
	var seam := bool(sc["seam"])
	var ratio := (" (%.1f×)" % (edge / interior)) if interior > 0.0 else ""
	_insp_seam_label.text = "Seam — wrap %.1f · centre %.1f levels%s: %s" % [edge, interior, ratio,
		"a visible line every tile width" if seam else "wraps cleanly"]
	_insp_seam_label.add_theme_color_override("font_color", DccTheme.c("warn" if seam else "text_dim"))
	_insp_seam_btn.disabled = not seam
	_insp_seam_btn.tooltip_text = ("Offset this variant by half and cross-blend the old edges over an eighth of the tile, as a new variant. The original stays as it is." if seam
		else "This variant already wraps by the report's measure (wrap difference within 1.25× the centre's), so there is nothing to fix.")


## AP-7: enable each verb chip from `as_refine_verbs` (the family rules), or
## disable it with the reason written into its tooltip. Fit all also runs on
## the BATCH selection, so it stays enabled with no art in this slot when
## something is selected.
func _refresh_refine_verbs(item_count: int) -> void:
	var rules := {}
	for r in _bridge.as_refine_verbs(_focused_uid):
		rules[String(r.get("verb", ""))] = r
	for v in REFINE_VERBS:
		var key := String(v[0])
		var b: Button = _refine_btns.get(key)
		if b == null:
			continue
		var why := ""
		if key == "fit_all":
			if item_count == 0 and _selected.is_empty():
				why = "No art in this slot, and nothing selected."
		elif item_count == 0:
			why = "No art in this slot yet."
		elif not rules.has(key):
			why = "Not available in this version of Cartalith."
		elif not bool(rules[key].get("ok", false)):
			why = String(rules[key].get("reason", "Does not apply to this family."))
			why = why.substr(0, 1).to_upper() + why.substr(1) + "."
		b.disabled = why != ""
		var tip := String(v[2])
		if key == "fit_all" and not _selected.is_empty():
			tip = "Give every variant of the %d selected slot(s) the Fit placement. Placement only: no pixel changes and no variant is added; Undo puts the old placements back." % _selected.size()
		b.tooltip_text = why if why != "" else tip


## Show what the last REFINE action did (or why it did nothing) under the
## chips, and on the status line.
func _refine_say(text: String, tone: String) -> void:
	_refine_note_uid = _focused_uid
	_insp_refine_note.text = text
	_insp_refine_note.visible = text != ""
	_insp_refine_note.add_theme_color_override("font_color", DccTheme.c("warn" if tone == "warn" else "text_dim"))
	_host.set_status("hint", text, tone)


## After a REFINE action that added variant `index` to the focused slot:
## remember it for Undo (with its content hash, so Undo can refuse a
## different image if the slot's list has shifted since), preview it, and
## refresh everything that shows counts.
func _refine_added(index: int, what: String) -> void:
	_dirty = true
	var made: Dictionary = _bridge.as_item_summary(_focused_uid, index)
	_refine_undo = {"kind": "variant", "uid": _focused_uid, "index": index, "hash": String(made.get("hash", "")), "what": what}
	_preview_index = index
	_refresh_grid()
	_refresh_inspector()
	_refresh_rail_counts()
	_refresh_status_line()


## AP-4: Make seamless on the previewed variant. Writes a new variant and
## previews it; a tile that already wraps writes nothing and says so.
func _on_make_seamless() -> void:
	if _focused_uid == "":
		return
	var r: Dictionary = _bridge.as_make_seamless(_focused_uid, _preview_index)
	if not bool(r.get("ok", false)):
		_refine_say("make seamless failed — %s" % String(r.get("error", "unknown error")), "warn")
		return
	if not bool(r.get("changed", false)):
		_refine_say("already wraps — nothing written", "accent")
		_refresh_inspector()
		return
	_refine_say("seamless variant %d added — wrap %.1f → %.1f levels; the original is unchanged" % [
		int(r["index"]) + 1, float(r["before_edge"]), float(r["after_edge"])], "accent")
	_refine_added(int(r["index"]), "seamless")


## The `Move to…` chip: lists the slots the previewed variant may move into in the picker sheet (`_build_move_sheet`).
## Labels are `"<Family> · <slot>"` (`AssetLibrarySession::move_targets`); the sheet groups by the family part.
func _on_move_to_pressed() -> void:
	if _focused_uid == "":
		return
	_move_targets = _bridge.as_move_targets(_focused_uid, _preview_index)
	if _move_targets.is_empty():
		return
	_build_move_sheet()
	## Everything below is in the root viewport's coordinates (`get_screen_transform` is, for a control inside an embedded
	## window too), which is where `Window.popup(rect)` of an embedded popup reads its rect.
	var xf := _insp_move_btn.get_screen_transform()
	var r := Rect2(xf.origin, _insp_move_btn.size * xf.get_scale())
	var touch := DccTheme.is_touch()
	var vp: Rect2 = get_tree().root.get_visible_rect()
	var margin := float(_move_px(8))
	var max_h := vp.size.y * MOVE_SHEET_MAX_FRAC
	## The list scrolls inside a frame no taller than MOVE_SHEET_MAX_FRAC of the view; a short list shrinks to fit.
	var rows_h: float = _move_list.get_combined_minimum_size().y
	_move_scroll.custom_minimum_size.y = 0.0
	var chrome: float = _move_sheet.get_contents_minimum_size().y
	_move_scroll.custom_minimum_size.y = minf(rows_h, maxf(120.0, max_h - chrome))
	var h: float = minf(chrome + _move_scroll.custom_minimum_size.y, vp.size.y - 2.0 * margin)
	## The sheet cannot be narrower than its content; a wide ask is clamped to the view.
	var min_w: float = _move_sheet.get_contents_minimum_size().x
	if DccTheme.is_phone():
		## A phone gets a bottom sheet: the view's width less a margin each side, resting on its bottom edge. A tablet's
		## view is wider than a list needs (measured: 1668 px), so it keeps the popover below, with its 44 px rows.
		var w := vp.size.x - 2.0 * margin
		_move_sheet.popup(Rect2i(Vector2i(int(vp.position.x + margin), int(vp.end.y - h - margin)), Vector2i(int(w), int(h))))
	else:
		## Under the chip, flipped above it when it would run off the bottom, clamped inside the view sideways.
		var w: float = minf(maxf(maxf(r.size.x, 380.0 if touch else 320.0), min_w), vp.size.x - 2.0 * margin)
		## Below the chip when it fits there, else above when it fits there, else on the roomier side with the list
		## shortened to fit (it scrolls), so the sheet never covers the chip it came from.
		var below: float = vp.end.y - margin - (r.end.y + 4.0)
		var above: float = r.position.y - 4.0 - (vp.position.y + margin)
		var go_below: bool = h <= below or (h > above and below >= above)
		h = minf(h, below if go_below else above)
		_move_scroll.custom_minimum_size.y = maxf(0.0, h - chrome)
		var y: float = r.end.y + 4.0 if go_below else r.position.y - 4.0 - h
		var x := clampf(r.position.x, vp.position.x + margin, vp.end.x - margin - w)
		_move_sheet.popup(Rect2i(Vector2i(int(x), int(y)), Vector2i(int(w), int(h))))
		## Focus only where a keyboard is a keystroke away: on a tablet it would raise the on-screen one over the list.
		if not touch:
			_move_search.grab_focus()


## A figure of the Move-to sheet's, in the sheet's own pixels. The sheet is a popup `Window` of its own, which this
## window's phone content scale does not reach (measured: a bare 44 drew 44 px, 40 dp at 1.094), so on a phone every
## size is scaled by the shell's `phone_px` and a 44 dp row comes out 44 x scale. Tablet and desktop: unchanged.
func _move_px(v: float) -> int:
	return _host.phone_px(v) if DccTheme.is_phone() and _host != null else int(v)


## Builds (or rebuilds, each press) the Move-to picker: search well, then the targets grouped under a mono band per family
## (the shell's menu group band, `DccWidgets.style_popup`'s `font_separator` look), every row at least the menu pitch tall
## (44 on touch, `DccTheme.MENU["pitch_t"]`). Typing filters rows by their full `Family · slot` label and hides a group
## whose rows all drop out. Chosen row -> `_on_move_target_picked(i)` with `i` the index into `_move_targets`.
func _build_move_sheet() -> void:
	var touch := DccTheme.is_touch()
	if _move_sheet == null:
		_move_sheet = PopupPanel.new()
		_move_sheet.name = "MoveSheet"
		add_child(_move_sheet)
		var pm := MarginContainer.new()
		for side in ["left", "right", "top", "bottom"]:
			pm.add_theme_constant_override("margin_" + side, _move_px(8))
		_move_sheet.add_child(pm)
		var v := VBoxContainer.new()
		v.add_theme_constant_override("separation", _move_px(6))
		pm.add_child(v)
		_move_search = LineEdit.new()
		_move_search.name = "MoveSearch"
		_move_search.placeholder_text = "Search slots…"
		_move_search.clear_button_enabled = true
		DccWidgets.well(_move_search, _move_px(10), _move_px(8) if touch else 4)
		_move_search.add_theme_font_size_override("font_size", _move_px(DccTheme.menu("fs_item", touch)))
		_move_search.text_changed.connect(_filter_move_sheet)
		v.add_child(_move_search)
		_move_scroll = ScrollContainer.new()
		_move_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
		_move_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
		v.add_child(_move_scroll)
		_move_list = VBoxContainer.new()
		_move_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		_move_list.add_theme_constant_override("separation", 0)
		_move_scroll.add_child(_move_list)
		_move_empty = Label.new()
		_move_empty.text = "No slot matches."
		_move_empty.visible = false
		_move_empty.add_theme_font_override("font", DccTheme.mono(0))
		_move_empty.add_theme_font_size_override("font_size", _move_px(DccTheme.FS_TINY))
		_move_empty.add_theme_color_override("font_color", DccTheme.c("text_ghost"))
		v.add_child(_move_empty)
	## The frame is repainted on every open so a palette flip since the last one shows (colours are baked at build).
	var panel := DccTheme.panel("panel", {"left": 1, "right": 1, "top": 1, "bottom": 1})
	panel.border_color = DccTheme.c("border")
	panel.shadow_color = Color(0, 0, 0, 0.55) if DccTheme.is_dark() else Color(0.137, 0.141, 0.122, 0.16)
	panel.shadow_size = 24
	## No margin of the stylebox's own, and the `PopupPanel` window is the content rect plus the shadow on every side (measured:
	## +24 px each way for `shadow_size` 24), so a rect passed to `popup()` is the CONTENT's and the shadow bleeds outside it.
	panel.set_content_margin_all(0)
	panel.shadow_offset = Vector2.ZERO   ## a non-zero offset shifts the content off the rect asked for (measured: +10 px)
	_move_sheet.add_theme_stylebox_override("panel", panel)
	_move_search.text = ""
	for c in _move_list.get_children():
		_move_list.remove_child(c)
		c.queue_free()
	_move_rows.clear()
	_move_heads.clear()
	_move_empty.visible = false
	var row_h := _move_px(DccTheme.menu("pitch", touch))
	var fs := _move_px(DccTheme.menu("fs_item", touch))
	var group := ""
	var head: Label = null
	var head_members: Array = []
	for i in _move_targets.size():
		var full := String((_move_targets[i] as Dictionary).get("label", ""))
		var cut := full.find(" · ")
		var fam := full.substr(0, cut) if cut >= 0 else ""
		var slot := full.substr(cut + 3) if cut >= 0 else full
		if fam != group or head == null:
			group = fam
			head = Label.new()
			head.text = fam.to_upper()
			head.add_theme_font_override("font", DccTheme.mono(2))
			head.add_theme_font_size_override("font_size", _move_px(DccTheme.menu("fs_group", touch)))
			head.add_theme_color_override("font_color", DccTheme.c("text_ghost"))
			head.custom_minimum_size.y = row_h * 0.6
			head.vertical_alignment = VERTICAL_ALIGNMENT_BOTTOM
			_move_list.add_child(head)
			head_members = []
			_move_heads.append({"head": head, "members": head_members})
		var b := Button.new()
		b.text = slot
		b.alignment = HORIZONTAL_ALIGNMENT_LEFT
		b.focus_mode = Control.FOCUS_NONE
		b.custom_minimum_size.y = row_h
		b.add_theme_font_size_override("font_size", fs)
		b.add_theme_color_override("font_color", DccTheme.c("text"))
		b.add_theme_color_override("font_hover_color", DccTheme.c("text_bright"))
		b.add_theme_color_override("font_pressed_color", DccTheme.c("text_bright"))
		var rest := DccTheme.flat(Color(0, 0, 0, 0))
		rest.content_margin_left = _move_px(DccTheme.menu("pad_x", touch))
		rest.content_margin_right = rest.content_margin_left
		var hov := DccTheme.flat(DccTheme.menu_highlight())
		hov.content_margin_left = rest.content_margin_left
		hov.content_margin_right = rest.content_margin_left
		b.add_theme_stylebox_override("normal", rest)
		b.add_theme_stylebox_override("hover", hov)
		b.add_theme_stylebox_override("pressed", hov)
		b.pressed.connect(_on_move_row_pressed.bind(i))
		_move_list.add_child(b)
		head_members.append(i)
		_move_rows.append({"btn": b, "label": full})
		if touch:
			DccWidgets.touch_release_button(b)


## Row `i` of the picker was chosen: close the sheet, then the same path the menu took.
func _on_move_row_pressed(i: int) -> void:
	_move_sheet.hide()
	_on_move_target_picked(i)


## Search box edit: show only the rows whose `Family · slot` label contains the text (case-insensitive) and the group
## bands that still have a row; say so when nothing matches.
func _filter_move_sheet(text: String) -> void:
	var q := text.strip_edges().to_lower()
	var any := false
	for h in _move_heads:
		var shown := false
		for i in (h["members"] as Array):
			var row: Dictionary = _move_rows[i]
			var on: bool = q == "" or String(row["label"]).to_lower().contains(q)
			(row["btn"] as Button).visible = on
			shown = shown or on
		(h["head"] as Label).visible = shown
		any = any or shown
	_move_empty.visible = not any


## A target chosen from the `Move to…` sheet: `as_move_item`, then the view follows. A refusal says why in the status
## line and changes nothing. When the move emptied a `Ground candidates` placeholder the slot is gone, so focus is dropped.
func _on_move_target_picked(id: int) -> void:
	if id < 0 or id >= _move_targets.size() or _focused_uid == "":
		return
	var row: Dictionary = _move_targets[id]
	var r: Dictionary = _bridge.as_move_item(_focused_uid, _preview_index, String(row.get("uid", "")))
	if not bool(r.get("ok", false)):
		_host.set_status("hint", "move failed — %s" % String(r.get("error", "unknown error")), "warn")
		return
	_dirty = true
	_host.set_status("hint", "moved to %s" % String(row.get("label", "")), "accent")
	_selected.clear()
	_preview_index = 0
	if bool(r.get("source_removed", false)):
		_focused_uid = ""
	_refresh_grid()
	_refresh_inspector()
	_refresh_rail_counts()
	_refresh_collections_rail()
	_refresh_status_line()


## AP-7: one REFINE verb on the previewed variant (`as_refine`), or Fit all
## (`as_fit_all`) on the selection or this slot. A verb writes a new variant
## and previews it; one with nothing to do writes nothing and says why.
func _on_refine_verb(key: String) -> void:
	if key == "fit_all":
		_on_fit_all()
		return
	if _focused_uid == "":
		return
	var r: Dictionary = _bridge.as_refine(_focused_uid, _preview_index, key)
	if not bool(r.get("ok", false)):
		_refine_say("%s: %s" % [key, String(r.get("error", "unknown error"))], "warn")
		return
	var note := String(r.get("note", ""))
	if not bool(r.get("changed", false)):
		_refine_say("%s — %s; nothing written" % [key, note], "accent")
		return
	_refine_say("variant %d added (%s) — %s; the original is unchanged" % [int(r["index"]) + 1, key, note], "accent")
	_refine_added(int(r["index"]), key)


## AP-7's Fit all: the BATCH selection when there is one, else the focused
## slot. Placement only; Undo restores the old placements it reports.
func _on_fit_all() -> void:
	var uids := _selected_uids()
	if uids.is_empty() and _focused_uid != "":
		uids.append(_focused_uid)
	if uids.is_empty():
		return
	var r: Dictionary = _bridge.as_fit_all(uids)
	if not bool(r.get("ok", false)):
		_refine_say("fit all failed — %s" % String(r.get("error", "unknown error")), "warn")
		return
	var moved: Array = r.get("moved", [])
	if moved.is_empty():
		_refine_say("fit all — every variant is already fitted; nothing changed", "accent")
		return
	_dirty = true
	_refine_undo = {"kind": "fit", "rows": moved, "what": "fit all"}
	_refine_say("fit all — %d variant(s) re-placed across %d slot(s); no pixel changed" % [moved.size(), uids.size()], "accent")
	_refresh_grid()
	_refresh_inspector()
	_refresh_status_line()


## Undo the last REFINE action (`_refine_undo`). A variant is removed only
## while its content hash still matches; a Fit all puts back each OLD
## placement only where the item is still the same image, and says how many
## it skipped.
func _on_refine_undo() -> void:
	if _refine_undo.is_empty():
		return
	var rec := _refine_undo
	_refine_undo = {}
	if String(rec.get("kind", "")) == "fit":
		var put := 0
		var skipped := 0
		for row in rec.get("rows", []):
			var uid := String(row["uid"])
			var idx := int(row["index"])
			var now: Dictionary = _bridge.as_item_summary(uid, idx)
			if String(now.get("hash", "")) != String(row.get("hash", "")) or String(row.get("hash", "")) == "":
				skipped += 1
				continue
			if _bridge.as_set_item_transform(uid, idx, float(row["scale"]), float(row["pan_x"]), float(row["pan_y"])):
				put += 1
			else:
				skipped += 1
		_dirty = true
		_refine_say("fit all undone — %d placement(s) put back%s" % [put,
			(", %d skipped (moved or changed since)" % skipped) if skipped > 0 else ""], "warn" if skipped > 0 else "accent")
	else:
		var uid := String(rec["uid"])
		var idx := int(rec["index"])
		var want := String(rec.get("hash", ""))
		var now: Dictionary = _bridge.as_item_summary(uid, idx)
		if want == "" or String(now.get("hash", "")) != want:
			_refine_say("undo skipped — that variant has moved or changed since", "warn")
			_refresh_inspector()
			return
		if _bridge.as_remove_item(uid, idx):
			_dirty = true
			_preview_index = maxi(0, idx - 1)
			_refine_say("%s variant removed; the original is as it was" % String(rec.get("what", "")), "accent")
		else:
			_refine_say("undo failed — that variant is gone", "warn")
	_refresh_grid()
	_refresh_inspector()
	_refresh_rail_counts()
	_refresh_status_line()


## The inspector's "+" tag chip: prompts for tags and applies them to the focused slot only (`as_batch_tag` with one uid).
func _on_tag_focused() -> void:
	if _focused_uid == "":
		return
	var uids := PackedStringArray([_focused_uid])
	_prompt_text("Tag %s" % _focused_uid, "Add tag(s) -- comma-separated:", "", func(t: String):
		_bridge.as_batch_tag(uids, t)
		_dirty = true
		_refresh_inspector()
		_refresh_status_line())

## `AssetValidator.run()` -- the real, ordered warning list, shown in a
## simple modal (the reference's own `alert`-style summary).
func _on_validate() -> void:
	var warnings: PackedStringArray = _bridge.as_validate()
	if _validate_btn != null:
		_validate_btn.text = "Validate" if warnings.is_empty() \
			else "Validate · %d warning%s" % [warnings.size(), "" if warnings.size() == 1 else "s"]
	## Variant C of `design/proposed-2026-09-05/Modal.dc.html`: a result, not a
	## question. The work already happened, so there is no Cancel -- only Done,
	## and Copy report, because the artboard's rule is that the list is never
	## the only record of it.
	##
	## **The artboard's two dot colours have one source between them, so only
	## one is drawn.** It draws `● dropped` and `● taken with a substitution`,
	## which would need a per-warning severity. `AssetValidator::run()`
	## (`cartalith-assets/src/library.rs`) returns a flat `Vec<String>` with no
	## severity field, and its own header states the contract these strings
	## carry: *"Warnings, not errors: a library with warnings still exports."*
	## Nothing is dropped and nothing is substituted, so a second dot class
	## would be a category this data cannot produce. `modal_legend()` reads the
	## classes back off the rows themselves, so the key names exactly the one
	## class that is on screen and would grow a second entry the moment a
	## severity arrives.
	var card := DccWidgets.modal_card(self,
		"Validation" if warnings.is_empty()
		else "Validation · %d warning%s" % [warnings.size(),
			"" if warnings.size() == 1 else "s"],
		DccWidgets.MODAL_WARNINGS, 420)
	var pack_name := String(_bridge.as_pack_info().get("name", ""))
	DccWidgets.modal_prose(card["body"],
		"%s checked. %s" % [
			pack_name if pack_name != "" else "This library",
			"No issues found." if warnings.is_empty()
				else "It still exports — every entry below is a warning, not an error."])
	if not warnings.is_empty():
		var list := DccWidgets.modal_list(card["body"])
		for w in warnings:
			DccWidgets.modal_list_row(list, "warn", String(w))
		DccWidgets.modal_legend(card["body"], list,
			{"warn": "exports anyway"})
	var choices := DccWidgets.modal_choices(card, {
		"safe": {"text": "Done", "on": func(): pass},
	})
	## Copy report, moved ahead of Done so the safe action keeps the last slot.
	## The list is never the only record of the run.
	var actions: HBoxContainer = choices["row"]
	var copy := DccWidgets.modal_quiet(actions, "Copy report", func():
		DisplayServer.clipboard_set("\n".join(warnings) if not warnings.is_empty()
			else "No issues found.")
		_host.set_status("hint", "validation report copied", "accent"))
	actions.move_child(copy, 0)
	DccWidgets.modal_present(card, _host)

## Every figure the CLEAR LIBRARY card can name, each from a real source.
##
## `filled`/`slots` are the same walk `_refresh_rail_counts()` does for the
## rail badges, and `items` is `as_pack_info()`'s own `total_items` -- the
## number the status line already prints, so the confirm and the status line
## cannot disagree. `collections` goes through `world_gen.as_collections()`
## directly for the reason `_refresh_collections_rail()` records: no bridge
## wrapper exists for it yet.
##
## **Keys are omitted, never defaulted.** A binary without `as_collections`
## produces a dictionary with no `collections` key rather than a `0`, because
## `0` is a legal collection count and would read as measured.
func _library_totals() -> Dictionary:
	var filled := 0
	var slots := 0
	for fam in FAMILIES:
		var key := String(fam["key"])
		var fam_slots: Array = _family_slots(key)
		for s in fam_slots:
			if bool(s.get("filled", false)):
				filled += 1
		slots += fam_slots.size() if bool(fam.get("custom", false)) \
			else (fam["slots"] as Array).size()
	var out := {"filled": filled, "slots": slots}
	var info: Dictionary = _bridge.as_pack_info()
	if info.has("total_items"):
		out["items"] = int(info["total_items"])
	if _bridge.world_gen != null and _bridge.world_gen.has_method("as_collections"):
		out["collections"] = (_bridge.world_gen.as_collections() as Array).size()
	return out

## Variant B of `design/proposed-2026-09-05/Modal.dc.html` -- the artboard's own
## worked example, down to "Clear 128 packs" naming the count in the button.
##
## The artboard's three rows were PACKS / SPRITES / ON DISK. Only one of those
## survives contact with this engine and it is renamed for what it is:
##
##   * **PACKS has no counterpart.** The library is a single editing session
##     with one `as_pack_info()` record, not a collection of installed packs;
##     there is no count of packs to show, so no row is drawn for one.
##   * **SPRITES** is `total_items`, drawn as ITEMS -- the word the rest of this
##     window and `AssetValidator` both use.
##   * **ON DISK is dashed.** `as_clear_library()` resets the in-memory session;
##     nothing in `cartalith-assets` reports a byte size, and the imported
##     source files are not this library's to measure.
func _on_clear_library() -> void:
	var totals := _library_totals()
	var card := DccWidgets.modal_card(self, "Clear library", DccWidgets.MODAL_DESTRUCTIVE)
	DccWidgets.modal_prose(card["body"],
		"Remove every imported item and custom slot from the asset library.")
	var stats := DccWidgets.modal_inset(card["body"], true)
	if totals.has("items"):
		DccWidgets.modal_stat(stats, "items", str(totals["items"]))
	else:
		## Names the missing `as_pack_info()`/`total_items` binding.
		DccWidgets.modal_stat_absent(stats, "items",
			"the item total is not available in this version of Cartalith")
	DccWidgets.modal_stat(stats, "filled slots",
		"%d / %d" % [totals["filled"], totals["slots"]])
	if totals.has("collections"):
		DccWidgets.modal_stat(stats, "collections", str(totals["collections"]))
	else:
		## Names the missing `as_collections()` binding.
		DccWidgets.modal_stat_absent(stats, "collections",
			"the collection count is not available in this version of Cartalith")
	## Ruling FR: the library is kept on this device, so its size is a real figure when the store is open.
	var on_disk := _bridge.as_store_size()
	if on_disk > 0:
		DccWidgets.modal_stat(stats, "on this device", _on_device_readout().trim_prefix(" · on this device, "))
	else:
		DccWidgets.modal_stat_absent(stats, "on this device",
			"the library is not being kept on this device in this session")
	DccWidgets.modal_foot(card["body"],
		"this also empties the copy kept on this device — the PNGs you imported from are not touched,"
		+ " and importing them again rebuilds the library")
	var count_text := "Clear %d item%s" % [int(totals["items"]),
		"" if int(totals["items"]) == 1 else "s"] if totals.has("items") \
		else "Clear the library"
	DccWidgets.modal_choices(card, {
		"cancel": "Cancel",
		"destructive": {"text": count_text, "on": func():
			_bridge.as_clear_library()
			_dirty = true
			_selected.clear()
			_focused_uid = ""
			_preview_index = 0
			_refresh_grid()
			_refresh_inspector()
			_refresh_import_button()
			_refresh_pack_status()
			_host.set_status("hint", "asset library cleared", "accent")},
	})
	DccWidgets.modal_present(card, _host)

# ---------------------------------------------------------------------------
# Pack status / pack metadata (AS-13's "Active pack" header)
# ---------------------------------------------------------------------------

## Refreshes everything that reads pack state: rail counts, Collections rail, pack metadata fields and the status line. Run on open and after `world_loaded`.
func _refresh_pack_status() -> void:
	_refresh_rail_counts()
	_refresh_collections_rail()
	_refresh_pack_info_fields(_bridge.as_pack_info())
	_refresh_status_line()

## Writes pack name/author/license into the three fields, skipping any field the user is editing so a refresh never replaces typed text.
func _refresh_pack_info_fields(info: Dictionary) -> void:
	if _pack_name_field == null:
		return
	# Don't clobber text the user is actively editing.
	if not _pack_name_field.has_focus():
		_pack_name_field.text = String(info.get("name", ""))
	if not _pack_author_field.has_focus():
		_pack_author_field.text = String(info.get("author", ""))
	if not _pack_license_field.has_focus():
		_pack_license_field.text = String(info.get("license", ""))

## Writes the three pack metadata fields to the engine (`as_set_pack_info`) and refreshes rail counts, which carry the pack name.
func _commit_pack_info() -> void:
	_bridge.as_set_pack_info(_pack_name_field.text, _pack_author_field.text, _pack_license_field.text)
	_refresh_rail_counts()

## Apply to map (the reference's `applyToMap()`): installs the library as the
## map's art. Clears `_dirty` only on success; a failure leaves it set and reports
## the engine's error.
func _on_apply_to_map() -> void:
	var result: Dictionary = _bridge.as_apply_to_map()
	if bool(result.get("ok", false)):
		_dirty = false
		_host.set_status("hint", "asset pack applied to the map", "accent")
	else:
		_host.set_status("hint", "apply failed — %s" % String(result.get("error", "unknown error")), "warn")
	_refresh_pack_status()

## Export pack .zip: gets the zip bytes from the engine, asks for a path through
## `DccBrowseDialog.choose_save_path` (starting at the asset-packs root), guards
## against overwriting and writes via `FileAccess`. Nothing is written if the
## engine refuses; a failed open is reported, not swallowed.
func _on_export_pack() -> void:
	## Ruling CQ Q8: the exported bytes keep the reference's blank-licence ->
	## "CC0" default, but the user is asked first. A licence still being typed
	## (the field has focus, so it has not committed on Enter or focus loss)
	## counts, so it is committed first. Only then: committing unconditionally
	## would write this window's possibly stale fields over metadata set from
	## Assets ▸ Asset pack ▸ Pack metadata… while the window was closed.
	if _pack_license_field != null and _pack_license_field.has_focus():
		_commit_pack_info()
	var licence := String(_bridge.as_pack_info().get("license", "")).strip_edges()
	if licence == "":
		_confirm_blank_licence_export()
		return
	_export_pack_confirmed()

## Q8's confirmation (Ruling CQ). Not destructive -- nothing is lost -- so the
## confirm variant: Cancel, then the safe, filled answer that names what it
## will write. Cancel says how to set a licence instead.
func _confirm_blank_licence_export() -> void:
	var card := DccWidgets.modal_card(_card_parent(), "Export without a licence",
		DccWidgets.MODAL_CONFIRM, _card_width(400))
	DccWidgets.modal_prose(card["body"],
		"This pack has no licence. Export writes \"CC0\" into pack.json, which tells anyone who receives it that the art is public domain. If the art is someone else's, cancel and fill in the licence under PACK METADATA first.")
	DccWidgets.modal_choices(card, {
		"cancel": "Cancel",
		"on_cancel": func():
			_host.set_status("hint", "export cancelled — the pack has no licence yet", "accent"),
		"safe": {"text": "Export as CC0", "on": func(): _export_pack_confirmed()},
	})
	DccWidgets.modal_present(card, _host)
	_settle_card(card)

## The export itself, once any licence question is answered: engine bytes,
## a save path, the overwrite guard and the write.
func _export_pack_confirmed() -> void:
	var result: Dictionary = _bridge.as_export_pack_bytes()
	if not bool(result.get("ok", false)):
		_host.set_status("hint", "export failed — %s" % String(result.get("error", "unknown error")), "warn")
		return
	var bytes: PackedByteArray = result.get("bytes", PackedByteArray())
	var suggested := "%s.zip" % _slug_name(String(result.get("name", "asset_pack")))
	## The asset-packs root, not `_picker_start_dir()`: a written pack is the
	## same kind of file `app.gd::open_asset_pack_picker()` reads back out of
	## that root, so writing it anywhere else would make the two halves of one
	## round trip disagree about where packs live.
	##
	## Name the branch, not the intention: `DccBrowseDialog.navigate()` falls
	## back to `home_dir()` when the requested directory does not exist, and no
	## `make_dir` in `godot-project/shell/` ever creates a storage root. On this
	## machine `DirAccess.dir_exists_absolute()` on the asset-packs root is
	## **false**, so this picker and `open_asset_pack_picker()` both open on
	## home -- agreeing by the fallback rather than by the root. The moment the
	## root exists, both follow it.
	DccBrowseDialog.choose_save_path(self, "Export pack .zip", "zip",
		DccSettings.storage_root("asset_packs"),
		"one .zip, %d bytes, importable by Assets ▸ Import asset pack .zip…" % bytes.size(),
		suggested, func(path: String): _overwrite_guard(path, func():
			var f := FileAccess.open(path, FileAccess.WRITE)
			if f == null:
				_host.set_status("hint", "export failed — could not open %s for writing" % path.get_file(), "warn")
			else:
				f.store_buffer(bytes)
				f.close()
				_host.set_status("hint", "exported %s (%d bytes)" % [path.get_file(), bytes.size()], "accent")))

# ---------------------------------------------------------------------------
# AP-1: opening a pack into the library (`ASSET_PACK_TOOLS_PROPOSAL.md`)
# ---------------------------------------------------------------------------

## The most rows a pack-import or report card lists before a quiet "N more"
## tail; Copy report always carries all of them. A labelled judgement: about
## two screens of rows at desktop density.
const CARD_ROW_CAP := 40

## Entry point from `app.gd::_import_asset_pack` once the engine's dry run has
## read the archive under its caps. `dry` is that dry run's result: when it
## names conflicts (slots that already hold art, or a pack name, author or
## licence the pack would change) the user is asked before anything is
## replaced; Cancel leaves the library exactly as it was. `applied_to_map`
## only changes the wording: the map was already loaded by the caller.
func open_pack_bytes(bytes: PackedByteArray, source: String, dry: Dictionary,
		applied_to_map: bool) -> void:
	var conflicts: PackedStringArray = dry.get("conflicts", PackedStringArray())
	if conflicts.is_empty():
		_finish_pack_import(bytes, source, "keep", applied_to_map)
		return
	_replace_card(source, conflicts,
		"the map already uses this pack; Cancel leaves the library as it is" if applied_to_map
		else "Cancel leaves the library and the map as they are",
		"pack not opened in the library — nothing replaced",
		func(): _finish_pack_import(bytes, source, "replace", applied_to_map))

## The Replace / Cancel question every import asks before overwriting art
## (AP-1's pack, AP-8's folder). Variant B of
## `design/proposed-2026-09-05/Modal.dc.html`: replacing art is irreversible
## here (the library has no undo), so the block wash and a named destructive
## action, with Cancel as the quiet dismissal.
func _replace_card(source: String, conflicts: PackedStringArray, foot: String,
		cancel_status: String, on_replace: Callable) -> void:
	var card := DccWidgets.modal_card(_card_parent(), "Replace library art",
		DccWidgets.MODAL_DESTRUCTIVE, _card_width(420))
	DccWidgets.modal_prose(card["body"],
		"%s would replace what the library already holds here:" % source)
	var list := DccWidgets.modal_list(_scrolled_list_parent(card["body"], conflicts.size()))
	for i in mini(conflicts.size(), CARD_ROW_CAP):
		DccWidgets.modal_list_row(list, "block", String(conflicts[i]))
	if conflicts.size() > CARD_ROW_CAP:
		DccWidgets.modal_list_row(list, "", "%d more" % (conflicts.size() - CARD_ROW_CAP))
	DccWidgets.modal_foot(card["body"], foot)
	DccWidgets.modal_choices(card, {
		"cancel": "Cancel",
		"on_cancel": func(): _host.set_status("hint", cancel_status, "accent"),
		"destructive": {"text": "Replace", "on": on_replace},
	})
	DccWidgets.modal_present(card, _host)
	_settle_card(card)

## Shrinks a just-presented card to its content, once its labels know their
## width. Measured 2026-10-18 (`_packopen_probe.gd` capture 02): the card was
## drawn the full window height with its content in the top half. An
## autowrapped label laid out at zero width first reports a minimum height of
## one word per line, `AcceptDialog.wrap_controls` grows the window to that,
## and it never shrinks. One frame later the widths are real, so
## `reset_size()` returns it to its true minimum. Not on a phone, where
## `phone_present()` sizes the card to the screen on purpose.
func _settle_card(card: Dictionary) -> void:
	if DccTheme.is_phone():
		return
	var dlg: AcceptDialog = card["dialog"]
	await get_tree().process_frame
	if is_instance_valid(dlg) and dlg.visible:
		dlg.reset_size()
		dlg.move_to_center()

## A card's reference width: `desktop` everywhere but a phone, where it falls
## back to the artboard's own `MODAL_W` (340). Measured 2026-10-18
## (`_packopen_probe.gd --vp 1080x2400`): a 460-wide card times the phone
## scale ran past the right edge of a 1080 px screen and cut off its Done
## button.
func _card_width(desktop: int) -> int:
	return DccWidgets.MODAL_W if DccTheme.is_phone() else desktop

## Where a card raised from this window parents: the window itself while it is
## open, else the app. A subwindow of a hidden `Window` is not drawn, and
## Import pack… reaches here from the menu with the library closed.
func _card_parent() -> Node:
	return self if visible else _host

## Runs the real import (`mode` "keep" or "replace"), refreshes everything that
## reads the library, and shows what happened per path: imported, skipped
## (the slot kept its art) or refused, each with the engine's reason.
func _finish_pack_import(bytes: PackedByteArray, source: String, mode: String,
		applied_to_map: bool) -> void:
	var r: Dictionary = _bridge.as_import_pack(bytes, source, mode)
	if not bool(r.get("ok", false)):
		_host.set_status("hint", "pack not opened — %s" % String(r.get("error", "unknown error")), "warn")
		return
	_dirty = true
	_refresh_pack_status()
	_refresh_grid()
	_refresh_inspector()
	_refresh_import_button()
	var imported := int(r.get("imported", 0))
	var skipped := int(r.get("skipped", 0))
	var refused := int(r.get("refused", 0))
	_host.set_status("hint", "%s: %d imported, %d skipped, %d refused" % [
		source, imported, skipped, refused], "accent" if refused == 0 else "warn")
	_show_pack_import_card(r, source, applied_to_map)

## Variant C (a result, not a question): Done, plus Copy report so the list is
## never the only record. One row per pack path; a row whose slot exists has
## a Show button that closes the card and focuses that slot.
func _show_pack_import_card(r: Dictionary, source: String, applied_to_map: bool,
		what: String = "Pack opened") -> void:
	var rows: Array = r.get("rows", [])
	var notes: PackedStringArray = r.get("notes", PackedStringArray())
	var imported := int(r.get("imported", 0))
	var card := DccWidgets.modal_card(_card_parent(),
		"%s · %d imported" % [what, imported], DccWidgets.MODAL_WARNINGS, _card_width(460))
	var lines: Array[String] = []
	var head := "%s: %d image%s imported, %d skipped, %d refused." % [source, imported,
		"" if imported == 1 else "s", int(r.get("skipped", 0)), int(r.get("refused", 0))]
	if r.has("name"):
		head += " Pack \"%s\"." % String(r["name"])
	## AP-8: a folder says what it was read as, and shows its licence text
	## (`ASSET_PACK_TOOLS_PROPOSAL.md` §5: many packs are licensed for use in
	## their own tool only, so the user sees the terms before using the art).
	if r.has("layout_label"):
		head += " Read as %s." % String(r["layout_label"])
	DccWidgets.modal_prose(card["body"], head)
	lines.append(head)
	if r.has("licence"):
		var lic := String(r["licence"])
		var shown_lic := lic if lic.length() <= 280 else lic.substr(0, 280) + "…"
		var lic_line := "Licence (%s), kept with each slot it filled: %s" % [
			String(r.get("licence_file", "")), shown_lic]
		DccWidgets.modal_prose(card["body"], lic_line)
		lines.append("Licence (%s): %s" % [String(r.get("licence_file", "")), lic])
	var list := DccWidgets.modal_list(_scrolled_list_parent(card["body"], rows.size() + notes.size()))
	var dots := {"imported": "good", "skipped": "warn", "refused": "block"}
	var shown := 0
	for n in notes:
		lines.append("note: " + String(n))
		if shown < CARD_ROW_CAP:
			DccWidgets.modal_list_row(list, "accent", String(n))
			shown += 1
	for row in rows:
		var d: Dictionary = row
		var status := String(d.get("status", ""))
		var text := "%s/%s · %s · %s" % [String(d.get("section", "")), String(d.get("id", "")),
			String(d.get("path", "")), status]
		if String(d.get("reason", "")) != "":
			text += " — " + String(d["reason"])
		lines.append(text)
		if shown < CARD_ROW_CAP:
			var line := DccWidgets.modal_list_row(list, String(dots.get(status, "warn")), text)
			_add_show_button(line, String(d.get("uid", "")), card)
			shown += 1
	## `lines` opens with the head (and, for a folder with one, the licence),
	## which are prose above the list, not rows of it.
	var lead := 2 if r.has("licence") else 1
	if lines.size() - lead > shown:
		DccWidgets.modal_list_row(list, "", "%d more — Copy report has every row" % (lines.size() - lead - shown))
	DccWidgets.modal_legend(card["body"], list, {"good": "imported", "warn": "skipped: the slot kept its art",
		"block": "refused", "accent": "note"})
	DccWidgets.modal_foot(card["body"],
		"also loaded onto the map" if applied_to_map
		else "the map is unchanged: Apply to map uses the library's art")
	var choices := DccWidgets.modal_choices(card, {"safe": {"text": "Done", "on": func(): pass}})
	var actions: HBoxContainer = choices["row"]
	var copy := DccWidgets.modal_quiet(actions, "Copy report", func():
		DisplayServer.clipboard_set("\n".join(lines))
		_host.set_status("hint", "pack import report copied", "accent"))
	actions.move_child(copy, 0)
	DccWidgets.modal_present(card, _host)
	_settle_card(card)

# ---------------------------------------------------------------------------
# AP-8: a folder of art into the library
# ---------------------------------------------------------------------------

## Entry point from `app.gd::_import_asset_folder` once the engine's dry run
## has walked and planned the folder (`as_import_folder(path, "dry_run")`).
## Asks before replacing art, exactly as a pack does (`_replace_card`), then
## imports and shows the per-file result. The map is never touched.
func open_folder_import(path: String, dry: Dictionary) -> void:
	var source := String(dry.get("folder", path.get_file()))
	var conflicts: PackedStringArray = dry.get("conflicts", PackedStringArray())
	if conflicts.is_empty():
		_finish_folder_import(path, "keep")
		return
	_replace_card(source, conflicts, "Cancel leaves the library as it is; the map is not changed",
		"folder not imported — nothing replaced",
		func(): _finish_folder_import(path, "replace"))

## Runs the folder import in `mode` ("keep" or "replace"), refreshes what
## reads the library, and shows the result card: one row per file, the
## layout it was read as, and its licence text when it has one.
func _finish_folder_import(path: String, mode: String) -> void:
	var r: Dictionary = _bridge.as_import_folder(path, mode)
	if not bool(r.get("ok", false)):
		_host.set_status("hint", "folder not imported — %s" % String(r.get("error", "unknown error")), "warn")
		return
	_dirty = true
	_refresh_pack_status()
	_refresh_grid()
	_refresh_inspector()
	_refresh_import_button()
	var folder := String(r.get("folder", path.get_file()))
	var refused := int(r.get("refused", 0))
	_host.set_status("hint", "%s: %d imported, %d skipped, %d refused" % [
		folder, int(r.get("imported", 0)), int(r.get("skipped", 0)), refused],
		"accent" if refused == 0 else "warn")
	_show_pack_import_card(r, folder, false, "Folder imported")

## A folder whose plan fills no slot: says so, with the dry run's notes (links
## skipped, files left out and why), so an empty result is never silent.
func show_folder_empty(dry: Dictionary, path: String) -> void:
	var card := DccWidgets.modal_card(_card_parent(), "Nothing to import",
		DccWidgets.MODAL_WARNINGS, _card_width(420))
	DccWidgets.modal_prose(card["body"], "%s holds no PNG image the library can use. Read as %s." % [
		String(dry.get("folder", path.get_file())), String(dry.get("layout_label", "a folder"))])
	var notes: PackedStringArray = dry.get("notes", PackedStringArray())
	if not notes.is_empty():
		var list := DccWidgets.modal_list(_scrolled_list_parent(card["body"], notes.size()))
		for i in mini(notes.size(), CARD_ROW_CAP):
			DccWidgets.modal_list_row(list, "accent", String(notes[i]))
	DccWidgets.modal_choices(card, {"safe": {"text": "Done", "on": func(): pass}})
	DccWidgets.modal_present(card, _host)
	_settle_card(card)

# ---------------------------------------------------------------------------
# AP-9: compare a pack with the library, and merge it
# ---------------------------------------------------------------------------

## The words each merge choice shows, keyed by `as_pack_merge`'s policy.
const MERGE_WORDS := {
	"keep_library": "Keep library: adds the slots only the pack fills and changes nothing the library already holds.",
	"keep_both": "Keep both: also adds the pack's images the library lacks as new variants of slots both fill (a ground tile holds one image, so the library's stays).",
	"take_pack": "Take pack: replaces the library's art with the pack's in every slot that differs, and takes the pack's name, author and licence.",
}

## Entry point from `app.gd::_compare_pack`: the diff card (`as_pack_diff`).
## Read-only until a merge choice is pressed. An empty diff says so; otherwise
## one row per slot that differs (only in the pack, only in the library, or
## different) and per pack field, then the three merge choices. A row whose
## slot the library has gets a Show button.
func compare_pack_bytes(bytes: PackedByteArray, source: String) -> void:
	var d: Dictionary = _bridge.as_pack_diff(bytes, source)
	if not bool(d.get("ok", false)):
		_host.set_status("hint", "pack not compared — %s" % String(d.get("error", "unknown error")), "warn")
		return
	var slots: Array = d.get("slots", [])
	var fields: Array = d.get("fields", [])
	if bool(d.get("empty", false)):
		var same := DccWidgets.modal_card(_card_parent(), "No differences",
			DccWidgets.MODAL_WARNINGS, _card_width(420))
		DccWidgets.modal_prose(same["body"],
			"%s and the library hold the same images in the same slots, with the same pack name, author and licence." % source)
		DccWidgets.modal_choices(same, {"safe": {"text": "Done", "on": func(): pass}})
		DccWidgets.modal_present(same, _host)
		_settle_card(same)
		_host.set_status("hint", "%s: no differences from the library" % source, "accent")
		return
	var counts := {"only_pack": 0, "only_library": 0, "differs": 0}
	for x in slots:
		var k := String((x as Dictionary).get("change", ""))
		counts[k] = int(counts.get(k, 0)) + 1
	var total := slots.size() + fields.size()
	var card := DccWidgets.modal_card(_card_parent(),
		"Compare · %d difference%s" % [total, "" if total == 1 else "s"],
		DccWidgets.MODAL_WARNINGS, _card_width(460))
	var head := "%s against the library: %d slot%s only in the pack, %d only in the library, %d different; %d pack field%s differ%s." % [
		source, counts["only_pack"], "" if counts["only_pack"] == 1 else "s", counts["only_library"],
		counts["differs"], fields.size(), "" if fields.size() == 1 else "s", "s" if fields.size() == 1 else ""]
	if int(d.get("refused", 0)) > 0:
		head += " %d of the pack's images could not be read and are left out." % int(d["refused"])
	DccWidgets.modal_prose(card["body"], head)
	var list := DccWidgets.modal_list(_scrolled_list_parent(card["body"], total))
	var dots := {"only_pack": "good", "only_library": "accent", "differs": "warn"}
	var words := {"only_pack": "only in the pack", "only_library": "only in the library", "differs": "different"}
	var shown := 0
	for x in slots:
		if shown >= CARD_ROW_CAP:
			break
		var sd: Dictionary = x
		var change := String(sd.get("change", ""))
		var text := "%s (%s) · %s · pack %d, library %d" % [String(sd.get("name", "")),
			String(sd.get("family", "")), String(words.get(change, change)),
			int(sd.get("pack_items", 0)), int(sd.get("library_items", 0))]
		if change == "differs":
			## `same_images` counts the pack's items whose image the library
			## also holds, so a pack holding one image twice counts it twice.
			text += "; %d of the pack's %d also in the library" % [int(sd.get("same_images", 0)),
				int(sd.get("pack_items", 0))]
		var line := DccWidgets.modal_list_row(list, String(dots.get(change, "warn")), text)
		if change != "only_pack":
			_add_show_button(line, String(sd.get("uid", "")), card)
		shown += 1
	for x in fields:
		if shown >= CARD_ROW_CAP:
			break
		var fd: Dictionary = x
		DccWidgets.modal_list_row(list, "warn", "pack %s: the pack has \"%s\", the library \"%s\"" % [
			String(fd.get("field", "")), String(fd.get("pack", "")), String(fd.get("library", ""))])
		shown += 1
	if total > shown:
		DccWidgets.modal_list_row(list, "", "%d more" % (total - shown))
	DccWidgets.modal_legend(card["body"], list, {"good": "only in the pack",
		"accent": "only in the library (a merge keeps it)", "warn": "different"})
	for key in ["keep_library", "keep_both", "take_pack"]:
		DccWidgets.modal_foot(card["body"], String(MERGE_WORDS[key]))
	## Two rows of two, so the card fits a phone's 340 dp width: the quiet and
	## the destructive merge above, Close and the safe merge below (the safe
	## answer rightmost, the destructive one never rightmost).
	var upper := DccWidgets.modal_actions(card["body"])
	var dlg: AcceptDialog = card["dialog"]
	var close_then := func(policy: String):
		if is_instance_valid(dlg):
			dlg.hide()
			dlg.queue_free()
		_merge_pack(bytes, source, policy)
	DccWidgets.modal_quiet(upper, "Keep both", close_then.bind("keep_both"))
	DccWidgets.modal_text_destructive(upper, "Take pack", close_then.bind("take_pack"))
	DccWidgets.modal_choices(card, {
		"cancel": "Close",
		"safe": {"text": "Keep library", "on": func(): _merge_pack(bytes, source, "keep_library")},
	})
	DccWidgets.modal_present(card, _host)
	_settle_card(card)

## Runs one merge (`as_pack_merge`), refreshes what reads the library, and
## shows what it did: slots added, replaced, given new variants or kept, the
## pack fields written, and why a policy did less than its name says.
func _merge_pack(bytes: PackedByteArray, source: String, policy: String) -> void:
	var r: Dictionary = _bridge.as_pack_merge(bytes, source, policy)
	if not bool(r.get("ok", false)):
		_host.set_status("hint", "pack not merged — %s" % String(r.get("error", "unknown error")), "warn")
		return
	_dirty = true
	_refresh_pack_status()
	_refresh_grid()
	_refresh_inspector()
	_refresh_import_button()
	var summary := "%s merged: %d slot%s added, %d replaced, %d given new variants, %d kept; %d image%s copied" % [
		source, int(r.get("added", 0)), "" if int(r.get("added", 0)) == 1 else "s", int(r.get("replaced", 0)),
		int(r.get("appended", 0)), int(r.get("kept", 0)), int(r.get("items", 0)),
		"" if int(r.get("items", 0)) == 1 else "s"]
	var written: PackedStringArray = r.get("fields", PackedStringArray())
	if not written.is_empty():
		summary += "; pack %s taken from the pack" % ", ".join(written)
	_host.set_status("hint", summary, "accent")
	var card := DccWidgets.modal_card(_card_parent(), "Merged", DccWidgets.MODAL_WARNINGS, _card_width(420))
	DccWidgets.modal_prose(card["body"], summary + ".")
	var notes: PackedStringArray = r.get("notes", PackedStringArray())
	if not notes.is_empty():
		var list := DccWidgets.modal_list(_scrolled_list_parent(card["body"], notes.size()))
		for n in notes:
			DccWidgets.modal_list_row(list, "accent", String(n))
	DccWidgets.modal_foot(card["body"], "the map is unchanged: Apply to map uses the library's art")
	DccWidgets.modal_choices(card, {"safe": {"text": "Done", "on": func(): pass}})
	DccWidgets.modal_present(card, _host)
	_settle_card(card)

## A list long enough to overflow the card goes inside a vertical scroller of
## bounded height. Vertical scrolling stays enabled (AUTO): a ScrollContainer
## with an axis DISABLED folds its child's minimum size into its own on that
## axis (`MISTAKES.md`), which is what the horizontal axis is meant to do here
## so the card keeps its width.
func _scrolled_list_parent(body: Control, row_count: int) -> Control:
	if row_count <= 8:
		return body
	var sc := ScrollContainer.new()
	sc.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	sc.vertical_scroll_mode = ScrollContainer.SCROLL_MODE_AUTO
	## A labelled judgement: about ten rows at desktop density.
	sc.custom_minimum_size.y = 300
	body.add_child(sc)
	var inner := VBoxContainer.new()
	inner.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	sc.add_child(inner)
	return inner

## A quiet Show button at the end of a card row, when `uid` names a slot that
## exists: closes the card and focuses the slot (`focus_slot`).
func _add_show_button(line: HBoxContainer, uid: String, card: Dictionary) -> void:
	if uid == "":
		return
	var dlg: AcceptDialog = card["dialog"]
	DccWidgets.modal_quiet(line, "Show", func():
		if is_instance_valid(dlg):
			dlg.hide()
			dlg.queue_free()
		focus_slot(uid))

## Opens the window if needed and focuses one slot: picks its family on the
## rail (the Unassigned imports row for that reserved set), selects the tile
## and fills the inspector; on a phone, moves to the slot pane. Answers false,
## changing nothing, when the engine does not know `uid`.
func focus_slot(uid: String) -> bool:
	var summary: Dictionary = _bridge.as_slot_summary(uid)
	if not bool(summary.get("ok", false)):
		return false
	if not visible:
		open()
	var fam := String(summary.get("family", ""))
	if fam == "custom" and String(summary.get("set", "")) == UNASSIGNED_SET:
		_select_unassigned()
	else:
		_select_family(fam)
	_selected = {uid: true}
	_focused_uid = uid
	_preview_index = 0
	_note_recent(uid)   ## AP-9
	for i in _slot_order.size():
		if String(_slot_order[i]["uid"]) == uid:
			_last_index = i
	_refresh_selection_visuals()
	_refresh_inspector()
	_refresh_import_button()
	if _phone:
		_show_phone_pane("slot")
	return true

# ---------------------------------------------------------------------------
# AP-2: the pack report
# ---------------------------------------------------------------------------

## The report card (`as_pack_report`). Variant C, a result: Done and Copy
## report. Rows are in the engine's order: Validate's warnings verbatim, the
## licence, per-slot findings in slot order, duplicates, empty families. A row
## that names a slot has a Show button that closes the card and focuses it.
## Read-only: nothing here changes the library.
func _on_report() -> void:
	var r: Dictionary = _bridge.as_pack_report()
	if not bool(r.get("ok", false)):
		_host.set_status("hint", "no report — %s" % String(r.get("error", "unknown error")), "warn")
		return
	var rows: Array = r.get("findings", [])
	var warns := 0
	for f in rows:
		if String((f as Dictionary).get("severity", "")) == "warn":
			warns += 1
	var card := DccWidgets.modal_card(_card_parent(),
		"Pack report · %d finding%s" % [rows.size(), "" if rows.size() == 1 else "s"],
		DccWidgets.MODAL_WARNINGS, _card_width(480))
	var pack_name := String(_bridge.as_pack_info().get("name", ""))
	var who := pack_name if pack_name != "" else "This library"
	var head := "%s: %d warning%s, %d note%s." % [who, warns, "" if warns == 1 else "s",
		rows.size() - warns, "" if rows.size() - warns == 1 else "s"]
	if rows.is_empty():
		head = "%s: nothing to report." % who
	DccWidgets.modal_prose(card["body"], head)
	var lines: Array[String] = [head]
	if not rows.is_empty():
		var list := DccWidgets.modal_list(_scrolled_list_parent(card["body"], rows.size()))
		var shown := 0
		for f in rows:
			var d: Dictionary = f
			var text := String(d.get("text", ""))
			if String(d.get("kind", "")) == "colour":
				## ET-E2's one honest line, from the report the engine kept at
				## import (`colour_note_for`), never re-worded here.
				var note := colour_note_for({"colour": d.get("colour", null)})
				text = note if note != "" else text
			var label := String(d.get("label", ""))
			var line_text := ("%s — %s" % [label, text]) if label != "" else text
			lines.append("[%s] %s" % [String(d.get("severity", "")), line_text])
			if shown < CARD_ROW_CAP:
				var row := DccWidgets.modal_list_row(list,
					"warn" if String(d.get("severity", "")) == "warn" else "text_ghost", line_text)
				_add_show_button(row, String(d.get("uid", "")), card)
				shown += 1
		if rows.size() > shown:
			DccWidgets.modal_list_row(list, "", "%d more — Copy report has every row" % (rows.size() - shown))
		DccWidgets.modal_legend(card["body"], list, {"warn": "warning", "text_ghost": "note"})
	DccWidgets.modal_foot(card["body"], "read-only: the report changes nothing in the library or the pack")
	var choices := DccWidgets.modal_choices(card, {"safe": {"text": "Done", "on": func(): pass}})
	var actions: HBoxContainer = choices["row"]
	var copy := DccWidgets.modal_quiet(actions, "Copy report", func():
		DisplayServer.clipboard_set("\n".join(lines))
		_host.set_status("hint", "pack report copied", "accent"))
	actions.move_child(copy, 0)
	DccWidgets.modal_present(card, _host)
	_settle_card(card)

## Where a picker that reads a loose image should open. All three stock
## `FileDialog`s this window used to raise set no `current_dir`, and a
## `FileDialog` that is not told one opens on the process working directory --
## measured at 4.7.1: a fresh `FileDialog` reports exactly `DirAccess.open(".")
## .get_current_dir()`, which for a run of this project is the `godot-project`
## folder. Nobody keeps their artwork there.
##
## So this is a change, not a translation. None of the four `DccSettings` roots
## is right for a user's own PNGs either, and the home directory is at least
## somewhere they have been; it is also the fallback `DccBrowseDialog
## ::navigate("")` already takes, named here so the choice is visible rather
## than accidental -- `vault_window.gd::_browse_vault()` passes `""` for the
## same reason.
##
## The pack export does not come through here; it asks for the asset-packs
## root instead, and lands here only when that root does not exist.
func _picker_start_dir() -> String:
	return DccBrowseDialog.home_dir()

## The overwrite prompt Godot's stock `FileDialog` performed for free in
## `FILE_MODE_SAVE_FILE` and `DccBrowseDialog` deliberately leaves to its
## caller (`choose_save_path`'s own doc: the caller "is the only side that
## knows what is about to be overwritten"). Measured against 4.7.1 on
## 2026-09-05: a stock save dialog driven at an existing file does not emit
## `file_selected` until *File "…" already exists. Do you want to overwrite
## it?* is answered. Same shape as `app.gd::save_project_as()`.
func _overwrite_guard(path: String, then: Callable) -> void:
	if not FileAccess.file_exists(path):
		then.call()
		return
	_host._confirm("Overwrite %s?" % path.get_file(),
		"That file already exists. Exporting replaces it.", "Overwrite", then)

## The reference's own `slugName` (`Cartalith Gen1 v2.10.html` line ~27011):
## lowercase, collapse every non-alphanumeric run to `_`, trim the ends, fall
## back to `"asset_pack"`.
func _slug_name(s: String) -> String:
	var out := s.to_lower()
	var re := RegEx.new()
	re.compile("[^a-z0-9]+")
	out = re.sub(out, "_", true)
	out = out.strip_edges().lstrip("_").rstrip("_")
	return out if out != "" else "asset_pack"

# ---------------------------------------------------------------------------
# Sprite-sheet slicer modal
#
# The canvas draws this as a 760 px card: a title bar with its own ✕, a sheet
# preview column, and a 274 px settings column that ends in a summary line and
# a Cancel / Slice pair. It used to be a single vertical stack of stock
# widgets, wide enough to clip its own labels.
# ---------------------------------------------------------------------------

## Builds the sprite-sheet slicer card once (the 760 px canvas card): title bar,
## `SheetPreview` column and settings column (grid numbers, toggles, chroma key,
## target/family/fill/name/set rows, summary, Cancel / Slice). It is parented to the
## shell, not this dialog (phone scale, see the inline note), and both close paths
## call `_close_slicer`. Columns/Rows 1..128 follow the engine's clamp; Margin
## 0..512, Spacing 0..256 and tolerance 0..150 are labelled judgements. Slice starts
## disabled until a sheet is loaded.
func _build_slicer_modal() -> void:
	_slicer = AcceptDialog.new()
	_slicer.title = "▦ SPRITE SHEET SLICER"
	## The library carries this window across a class swap (`represent_capture()`), so the shell's walk must not count it as open.
	_slicer.set_meta(DccShell.REPRESENTED_BY_OWNER_META, true)
	_slicer.get_ok_button().hide()
	_slicer.borderless = true
	## The canvas floats this card on `box-shadow:0 30px 90px rgba(0,0,0,.7)` --
	## the one place in the whole shell where anything is raised off the ground.
	var card := DccTheme.outline("line", "panel")
	card.shadow_color = Color(0, 0, 0, 0.6)
	card.shadow_size = 18
	card.shadow_offset = Vector2(0, 10)
	_slicer.add_theme_stylebox_override("panel", card)
	_slicer.add_theme_constant_override("buttons_min_height", 0)
	_slicer.add_theme_constant_override("margin", 0)
	_slicer.size = Vector2i(W_SLICER, H_SLICER)
	## Closing by ESC must drop the engine-side sheet just like Cancel does, or
	## a ~24MB decoded raster outlives the modal that owns it.
	_slicer.close_requested.connect(_close_slicer)
	_slicer.canceled.connect(_close_slicer)
	## PH-12: parented to the SHELL, not to this dialog. An embedded subwindow
	## is laid out in its parent viewport's own 2D space, and on a phone this
	## dialog's viewport is content-scaled by `phone_scale()` -- so a slicer
	## sized to fill "the screen" from inside it would be sized in units 3.66x
	## larger than the screen's. That is the same physical-pixels-vs-parent-
	## space confusion `_popup_full()` records above, one level further in.
	## Parenting it to the shell puts it in the same unscaled space every other
	## phone window measures itself against, and costs nothing on the desktop:
	## the two `_close_slicer` connections above plus the Close chip's own call
	## are what keep it from outliving this window, not the parent link (see
	## the 2026-08-20 stranded-modal note in `_build_window_bar()`).
	(_host if _host != null else self).add_child(_slicer)
	_slicer_phone = DccWidgets.phone_window(_slicer, _host)

	var outer := VBoxContainer.new()
	outer.add_theme_constant_override("separation", 0)
	_slicer.add_child(outer)

	var title_wrap := PanelContainer.new()
	title_wrap.add_theme_stylebox_override("panel", DccTheme.panel("panel", {"bottom": 1}))
	var title_pad := _pad(title_wrap, 16, 11, 16, 11)
	var title_row := HBoxContainer.new()
	title_pad.add_child(title_row)
	var t := DccTheme.mono_label("%s SPRITE SHEET SLICER" % DccIcons.SYMBOLS["panels"],
		"text_bright", DccTheme.FS_MICRO, 2, true)
	t.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	title_row.add_child(t)
	_text_button(title_row, DccIcons.SYMBOLS["cross"], func(): _close_slicer())
	outer.add_child(title_wrap)

	## PH-12: the canvas's two columns are a flexible preview beside a fixed
	## 274 px settings stack -- 70% of a phone's 393 dp before the preview gets
	## anything. They stack, preview over settings, exactly as
	## `city_viewer_window.gd` stacks its canvas over its info column.
	var body: BoxContainer = VBoxContainer.new() if _slicer_phone else HBoxContainer.new()
	body.add_theme_constant_override("separation", 0)
	body.size_flags_vertical = Control.SIZE_EXPAND_FILL
	outer.add_child(body)

	# -- left: sheet preview --------------------------------------------------
	var left := PanelContainer.new()
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left.add_theme_stylebox_override("panel", DccTheme.panel("panel", {"right": 1}))
	var left_pad := _pad(left, 16, 16, 16, 16)
	var left_col := VBoxContainer.new()
	left_col.add_theme_constant_override("separation", 9)
	left_pad.add_child(left_col)
	_sheet_preview = SheetPreview.new()
	## A fixed band under a scrolling settings column, for the same reason
	## `city_viewer_window.gd` gives: "the leftover height" is not a well-defined
	## quantity once the column below scrolls.
	_sheet_preview.custom_minimum_size = Vector2(0,
		PHONE_SHEET_PREVIEW if _slicer_phone else H_SHEET_PREVIEW)
	_sheet_preview.owner_window = self
	_sheet_preview.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_sheet_preview.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_sheet_preview.tooltip_text = "Wheel to zoom · middle-drag to pan · click a cell to pick it (view only -- Slice still cuts the whole grid) · drag the dot to set Margin."
	left_col.add_child(_sheet_preview)
	var preview_foot := HBoxContainer.new()
	preview_foot.add_theme_constant_override("separation", 10)
	_sheet_readout = DccTheme.mono_label("no sheet chosen", "text_faint", DccTheme.FS_TINY)
	_sheet_readout.clip_text = true
	_sheet_readout.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	preview_foot.add_child(_sheet_readout)
	_slicer_reset_view_btn = _text_button(preview_foot, "Reset view", func(): _sheet_preview.reset_view())
	left_col.add_child(preview_foot)
	var choose := _chip(left_col, "Choose image…", func(): _pick_sheet_image())
	choose.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
	body.add_child(left)

	# -- right: settings ------------------------------------------------------
	var right := PanelContainer.new()
	right.add_theme_stylebox_override("panel", DccTheme.panel("panel"))
	var side := VBoxContainer.new()
	side.add_theme_constant_override("separation", 10)
	if _slicer_phone:
		## PH-12. Fourteen rows of `66px label · control` at §13's 44 dp floor is
		## ~700 dp of column in a screen that has ~610 of them under the preview
		## band. A desktop column that merely fits is a phone column that has to
		## scroll; without this the Cancel/Slice foot -- the only way to run the
		## thing -- is below the bottom edge with nothing to reach it.
		right.size_flags_vertical = Control.SIZE_EXPAND_FILL
		var side_scroll := ScrollContainer.new()
		side_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
		side_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
		right.add_child(side_scroll)
		var side_pad := _pad(side_scroll, 16, 16, 16, 16)
		side_pad.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		side.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		side_pad.add_child(side)
	else:
		right.custom_minimum_size.x = W_SLICER_SIDE
		_pad(right, 16, 16, 16, 16).add_child(side)
	body.add_child(right)

	## 128 is the engine's own ceiling (`clampInt(v,1,128)`, ported as
	## `slicer::clamp_grid_count`), so the spinbox cannot ask for a grid the
	## engine would silently clamp behind the user's back.
	_slicer_cols = _slicer_number(side, "Columns", 1, 128, 6)
	_slicer_rows = _slicer_number(side, "Rows", 1, 128, 4)
	_slicer_margin = _slicer_number(side, "Margin", 0, 512, 0)
	_slicer_spacing = _slicer_number(side, "Spacing", 0, 256, 0)
	## AS-17: a cols/rows edit reshapes the grid a dragged line array was
	## built for, so it goes stale under whatever fingers it -- reset to
	## uniform (`compute_cells`'s own fallback) rather than carried over onto
	## a grid it no longer describes. `_slicer_number`'s own `value_changed`
	## connection above already calls `_refresh_slicer_summary()`; this is a
	## second, independent connection, not a replacement for it.
	_slicer_cols.value_changed.connect(func(_v): _slicer_col_lines = PackedFloat64Array())
	_slicer_rows.value_changed.connect(func(_v): _slicer_row_lines = PackedFloat64Array())

	_slicer_trim = _slicer_check(side, "Trim transparent edges", false,
		func(v: bool): _slice_trim = v,
		"Crops each cell to its content, using the same transparency threshold as Skip empty cells.")
	_slicer_skip = _slicer_check(side, "Skip empty cells", true,
		func(v: bool): _slice_skip_empty = v; _refresh_slicer_summary(),
		"isBlank: a cell with no pixel over alpha 8 is dropped rather than added. On by default, as in the reference.")
	## `background → transparent` -- the reference's *own* second pixel toggle
	## (`#alChEnable`/`#alChTol`), which the canvas omits. Real, so it is here.
	_slicer_chroma = _slicer_check(side, "Background → transparent", false,
		func(v: bool): _slice_chroma = v; _refresh_slicer_summary(),
		"applyChroma: pixels within Tolerance of the keyed colour have their alpha zeroed, per cell.")
	var chroma_row := _slicer_row(side, "Key · tol")
	_slicer_chroma_color = ColorPickerButton.new()
	_slicer_chroma_color.color = Color(1, 1, 1)
	_slicer_chroma_color.edit_alpha = false
	_slicer_chroma_color.custom_minimum_size = Vector2(38, 22)
	_slicer_chroma_color.focus_mode = Control.FOCUS_NONE
	## **The one control in this window that carried no override of any kind.**
	## `_wincensus_probe.gd`, before this block:
	##
	##   ColorPickerButton  box-:["normal","hover","pressed","disabled"]
	##                      ink-:[all four]
	##
	## -- so it drew Godot's stock rounded slab around the swatch, in a modal
	## where its own row neighbour (a `SpinBox`) is a `_well()` and the two
	## rows under it are `_style_option()` dropdowns. `ColorPickerButton` is a
	## `BaseButton`, so the four states are the same four, and the outline is
	## the same `_box("line", "", …)` those siblings take: the swatch is the
	## value and the hairline is the well around it, which is this canvas's own
	## treatment for a bordered value everywhere else in the file.
	##
	## `px`/`py` are **2, not the `_well()` default 9/4, and the reason first
	## written here was wrong.** It claimed 9 px of margin would push the
	## control's own minimum past the authored 38 px and move the row.
	## `_winconform_probe.gd` mutated it both ways -- `_box("line","",0,0)`
	## and `_box("line","",9,4)` -- and the laid-out control stayed **38 x 22**
	## in both, because `custom_minimum_size` above is the larger term and the
	## margins never bind. Both mutants survived, which is what surfaced it.
	##
	## So the figure is not a geometry constraint; it is the inset between the
	## hairline and the swatch, and 2 is derived rather than measured: no
	## canvas in `design/mcp-2026-09-07/` draws a colour swatch anywhere, so
	## there is nothing to take a literal from, and this keeps the border
	## legible as a border rather than as a ring the swatch is painted over.
	## It is pinned in the probe so a change is deliberate.
	##
	## This is a local repair and it is deliberately not generalised: the other
	## three `ColorPickerButton`s in the shell (`right_dock.gd`,
	## `faction_roster_window.gd`, `workspaces/cartography_workspace.gd`) are
	## equally stock and are outside this lane's files. **Reported, and the
	## honest home for it is a `DccWidgets.swatch()` none of the four have.**
	for cp_state in ["normal", "hover", "pressed", "disabled"]:
		_slicer_chroma_color.add_theme_stylebox_override(cp_state,
			_box("line", "", 2, 2))
	_slicer_chroma_color.color_changed.connect(func(_c: Color): _refresh_slicer_summary())
	## OK / Cancel / was-now. A non-OK close restores the opening key colour (the
	## helper sets `.color` itself) and the summary, which reads that colour, is
	## refreshed through the same call the live change makes.
	DccWidgets.confirmable_color(_slicer_chroma_color, func(_c: Color): _refresh_slicer_summary())
	chroma_row.add_child(_slicer_chroma_color)
	_slicer_chroma_tol = SpinBox.new()
	_slicer_chroma_tol.min_value = 0
	_slicer_chroma_tol.max_value = 150
	_slicer_chroma_tol.value = 40
	_slicer_chroma_tol.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_well(_slicer_chroma_tol.get_line_edit(), 8, 3)
	_slicer_chroma_tol.value_changed.connect(func(_v): _refresh_slicer_summary())
	chroma_row.add_child(_slicer_chroma_tol)

	var target_row := _slicer_row(side, "Assign to")
	_slicer_target = OptionButton.new()
	_slicer_target.focus_mode = Control.FOCUS_NONE
	_slicer_target.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_slicer_target.tooltip_text = "Where the cells land. The last option fills a family slot by slot."
	for t2 in SLICE_TARGETS:
		_slicer_target.add_item(String(t2["label"]))
	_style_option(_slicer_target, true)
	_slicer_target.item_selected.connect(func(i: int):
		_slice_target_index = i
		_refresh_slicer_target_controls())
	DccWidgets.style_popup(_slicer_target.get_popup())
	target_row.add_child(_slicer_target)

	var fam_row := _slicer_row(side, "Family")
	_slicer_family = OptionButton.new()
	_slicer_family.focus_mode = Control.FOCUS_NONE
	_slicer_family.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	for f in FAMILIES:
		_slicer_family.add_item("%s · %s" % [String(f["code"]), String(f["title"])])
	_style_option(_slicer_family, false)
	_slicer_family.item_selected.connect(func(i: int): _slice_family_index = i)
	DccWidgets.style_popup(_slicer_family.get_popup())
	fam_row.add_child(_slicer_family)

	var fill_row := _slicer_row(side, "Fill from")
	var fill_box := HBoxContainer.new()
	fill_box.add_theme_constant_override("separation", 2)
	fill_row.add_child(fill_box)
	_slicer_fill_chips["first"] = _segment(fill_box, "first empty", func(): _set_fill(false))
	_slicer_fill_chips["over"] = _segment(fill_box, "overwrite", func(): _set_fill(true))
	_set_fill(false)

	var name_row := _slicer_row(side, "New name")
	_slicer_name = LineEdit.new()
	_slicer_name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_well(_slicer_name, 8, 3)
	name_row.add_child(_slicer_name)
	var set_row := _slicer_row(side, "Custom set")
	_slicer_set = LineEdit.new()
	_slicer_set.text = "Default"
	_slicer_set.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_well(_slicer_set, 8, 3)
	set_row.add_child(_slicer_set)

	side.add_child(DccTheme.spacer())
	_slicer_summary = DccTheme.mono_label("", "text_ghost", DccTheme.FS_TINY)
	_slicer_summary.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_slicer_summary.custom_minimum_size.x = W_SLICER_SIDE - 32
	## Backed by `cartalith-assets::slicer`, a port of the reference's SpriteSheetImporter.
	_slicer_summary.tooltip_text = "Every control here is live. The grid, the cell detection and the slice itself all run in the engine; the overlay draws the exact rectangles the slice will cut. Slicing is non-destructive -- the sheet stays loaded, so you can re-slice it with different settings."
	side.add_child(_slicer_summary)

	var foot := HBoxContainer.new()
	foot.add_theme_constant_override("separation", 6)
	side.add_child(foot)
	var cancel := _chip(foot, "Cancel", func(): _close_slicer(), false, 0, 7)
	cancel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	cancel.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
	_slice_btn = _chip(foot, "Slice", func(): _on_slice(), true, 0, 7)
	_slice_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_slice_btn.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
	_slice_btn.disabled = true
	_slice_btn.tooltip_text = "Choose a sprite sheet first."
	_refresh_slicer_target_controls()
	_refresh_slicer_summary()

## The slicer column's own `66px label · control` row (canvas value).
static func _slicer_row(parent: Control, label_text: String) -> HBoxContainer:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 10)
	var l := DccTheme.label(label_text, "text_dim", DccTheme.FS_SMALL)
	l.custom_minimum_size.x = 66
	l.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	row.add_child(l)
	parent.add_child(row)
	return row

## A labelled integer SpinBox row for the slicer. Any edit refreshes the summary and overlay, so the preview cannot describe a different grid than Slice will cut.
func _slicer_number(parent: Control, label_text: String, lo: int, hi: int, value: int) -> SpinBox:
	var row := _slicer_row(parent, label_text)
	var sb := SpinBox.new()
	sb.min_value = lo
	sb.max_value = hi
	sb.step = 1
	sb.value = value
	sb.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_well(sb.get_line_edit(), 8, 3)
	sb.value_changed.connect(func(_v): _refresh_slicer_summary())
	row.add_child(sb)
	return sb

## The canvas writes a slicer toggle as an accent `☑` followed by a body-text
## label -- a typographic mark, not a boxed control, and two colours in one
## row. Godot's `CheckBox` brings the stock theme's filled slab *and* a system
## fallback that draws U+2611 as a colour emoji, so this is a borderless toggle
## `Button` hosting two Plex labels instead (the same trick the family rail
## uses to get aligned columns inside a button).
static func _slicer_check(parent: Control, label_text: String, value: bool,
		on_change: Callable, tip: String) -> Button:
	var b := Button.new()
	b.toggle_mode = true
	b.button_pressed = value
	b.focus_mode = Control.FOCUS_NONE
	b.custom_minimum_size.y = 22
	b.tooltip_text = tip
	for sb_name in ["normal", "pressed", "hover", "hover_pressed", "focus"]:
		b.add_theme_stylebox_override(sb_name, DccTheme.empty())

	var row := HBoxContainer.new()
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_theme_constant_override("separation", 10)
	row.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	b.add_child(row)
	var mark := DccTheme.mono_label(
		DccIcons.SYMBOLS["checked"] if value else DccIcons.SYMBOLS["unchecked"],
		"accent" if value else "text_ghost", DccTheme.FS_SMALL)
	mark.custom_minimum_size.x = 12
	mark.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	mark.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(mark)
	var l := DccTheme.label(label_text, "text", DccTheme.FS_SMALL)
	l.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	l.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(l)

	b.toggled.connect(func(v: bool):
		mark.text = DccIcons.SYMBOLS["checked"] if v else DccIcons.SYMBOLS["unchecked"]
		mark.add_theme_color_override("font_color",
			DccTheme.c("accent") if v else DccTheme.c("text_ghost"))
		on_change.call(v))
	parent.add_child(b)
	return b

## Restyles an `OptionButton` as the canvas's outline dropdown: mono tiny font,
## `line` (or accent) border, `line_soft` hover. The one shared look for the
## slicer's dropdowns and the window-bar sort chip.
static func _style_option(ob: OptionButton, accent: bool) -> void:
	var token := "accent" if accent else "line"
	ob.add_theme_font_override("font", DccTheme.mono(0))
	ob.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
	ob.add_theme_color_override("font_color",
		DccTheme.c("text_bright") if accent else DccTheme.c("text"))
	ob.add_theme_color_override("font_disabled_color", DccTheme.c("text_ghost"))
	for sb_name in ["normal", "pressed", "focus"]:
		ob.add_theme_stylebox_override(sb_name, _box(token, "", 9, 4))
	ob.add_theme_stylebox_override("hover", _box(token, "line_soft", 9, 4))
	ob.add_theme_stylebox_override("disabled", _box("line_soft", "", 9, 4))

## Sets the slicer's Fill from mode (false = first empty slot, true = overwrite) and lights the matching segment.
func _set_fill(overwrite: bool) -> void:
	_slice_overwrite = overwrite
	_set_segment_on(_slicer_fill_chips["first"], not overwrite)
	_set_segment_on(_slicer_fill_chips["over"], overwrite)

## Shows the slicer, first popping the library if it is not open. Refreshes which controls the current target uses. On a phone it is presented full-screen; on desktop centred at its card size.
func _open_slicer() -> void:
	if not visible:
		_popup_full()
	## Ruling FP: opened from the Pins category, a slice into custom icons lands in the Pins set (so every cell is a pin).
	if _current_family == "pins" and _slicer_set != null and _slicer_set.text == "Default":
		_slicer_set.text = PINS_SET
	_refresh_slicer_target_controls()
	if DccWidgets.phone_present(_slicer, _host):
		_host.phone_fit(_slicer, 1.0)   ## PH-12; idempotent, so only new rows pay.
		return
	## F38 (owner findings 2026-11-21: "buttons ... fall behind window edges"): the card's column is a bare Control child, so on the
	## tablet (44 px row floors) its minimum is taller than the 560 px card and Choose image, Cancel and Slice were drawn below the
	## window edge. The card opens at least as large as that minimum (the popup still clamps it to the viewport).
	var need := Vector2i(W_SLICER, H_SLICER)
	for ch in _slicer.get_children():
		if ch is Control:
			need = need.max(Vector2i((ch as Control).get_combined_minimum_size()))
	_slicer.popup_centered(need)

## Closing drops the engine-side sheet too -- a decoded 3072×2048 sheet is
## ~24MB of RGBA the session has no reason to hold once the modal is gone.
func _close_slicer() -> void:
	if _sheet_loaded:
		_bridge.as_clear_sheet()
		_sheet_loaded = false
	_slicer.hide()

## Hosted on `_slicer`, not on `self` -- the only picker in this window that
## is, and the stock dialog it replaces was parented the same way. Kept rather
## than tidied because `_slicer.exclusive` is `true` (measured, not assumed:
## `AcceptDialog` sets it in its constructor), and an exclusive window is the
## one shape where *which* node you parent to changes who receives input. A
## host swap here would need testing against a live slicer; the swap this
## batch is making does not, because the parent is unchanged.
##
## `DccBrowseDialog._shell_of()` walks up from whatever node it is handed
## until it finds `is_phone()`, so a `Window` host costs it nothing -- the
## same thing `open_project_dialog.gd::_browse_from_disk()` relies on.
func _pick_sheet_image() -> void:
	DccBrowseDialog.choose_file(_slicer, "Choose sprite sheet",
		PackedStringArray(["png"]), _picker_start_dir(),
		"one .png; the slicer cuts it into cells, it is not imported as-is",
		func(path: String): _load_sheet_image(path))

## ET-E2: the one honest line an import's `colour` dictionary earns, or "" when there is nothing to say. Says "converted from <source> to sRGB" only when `converted` is true, appends each warning verbatim, and returns "" for an old binary (no `colour` key), an untagged or sRGB file, or a missing/ill-typed field -- a field the engine omitted is never defaulted into text. Must never invent a colour space or claim a conversion the engine did not report.
static func colour_note_for(result: Dictionary) -> String:
	var colour = result.get("colour", null)
	if not (colour is Dictionary):
		return ""
	var parts: Array[String] = []
	if bool(colour.get("converted", false)) and colour.get("source", null) is String and String(colour["source"]) != "":
		parts.append("converted from %s to sRGB" % String(colour["source"]))
	var warnings = colour.get("warnings", null)
	if warnings is PackedStringArray or warnings is Array:
		for w in warnings:
			if String(w) != "":
				parts.append(String(w))
	return " · ".join(parts)

## The image goes to the engine (which owns the slice) *and* to a local
## `ImageTexture` (which is only ever drawn). Godot's own decoder is not asked
## for anything the engine then trusts -- if `as_load_sheet` refuses the bytes,
## the preview is cleared too, so the modal can never show a sheet the engine
## does not hold.
func _load_sheet_image(path: String) -> void:
	var bytes := FileAccess.get_file_as_bytes(path)
	if bytes.is_empty():
		_sheet_readout.text = "could not read %s" % path.get_file()
		return
	var result: Dictionary = _bridge.as_load_sheet(path.get_file(), bytes)
	if not bool(result.get("ok", false)):
		_clear_sheet_preview()
		_sheet_readout.text = "%s: %s" % [path.get_file(), String(result.get("error", "load failed"))]
		return
	var img := Image.new()
	if img.load(path) != OK:
		_clear_sheet_preview()
		_sheet_readout.text = "%s decoded in the engine but not for preview" % path.get_file()
		return
	_sheet_image = img
	_sheet_loaded = true
	_sheet_preview.img_tex = ImageTexture.create_from_image(img)
	_sheet_preview.reset_view()   ## a new sheet starts fit-to-view, not wherever the last one was panned/zoomed to
	_sheet_preview.selected_cell = -1
	## `loadSheet`'s own `this.resetLines()` (reference line 27837): a new
	## sheet starts with uniform lines, not whatever the previous one's got
	## dragged to.
	_slicer_col_lines = PackedFloat64Array()
	_slicer_row_lines = PackedFloat64Array()
	_sheet_readout.text = "%s · %d × %d" % [
		path.get_file(), int(result.get("w", 0)), int(result.get("h", 0))]
	var sheet_note := colour_note_for(result)
	if sheet_note != "":
		_sheet_readout.text += " · " + sheet_note
	_refresh_slicer_summary()

## Resets slicer state to "no sheet": drops the local image, the preview texture, selection and any dragged lines, then refreshes the summary. Does not clear the engine-side sheet (`_close_slicer` does).
func _clear_sheet_preview() -> void:
	_sheet_image = null
	_sheet_loaded = false
	_sheet_preview.img_tex = null
	_sheet_preview.reset_view()
	_sheet_preview.selected_cell = -1
	_slicer_col_lines = PackedFloat64Array()
	_slicer_row_lines = PackedFloat64Array()
	_sheet_preview.queue_redraw()
	_refresh_slicer_summary()

## The slicer modal's four numbers and three toggles, in `as_slice_preview`/
## `as_slice_apply`'s own `opts` shape. One builder for both calls, so the
## preview can never describe a different grid than the slice cuts. AS-17
## adds two more, both optional: `col_lines`/`row_lines` (a dragged interior
## line's fractions -- omitted, not sent empty, so the engine's own uniform
## default takes over) and `only_cell` (the selected cell's flat index, so
## `as_slice_apply` narrows to it instead of the whole grid).
func _slice_opts() -> Dictionary:
	var opts := {
		"cols": int(_slicer_cols.value),
		"rows": int(_slicer_rows.value),
		"margin": _slicer_margin.value,
		"spacing": _slicer_spacing.value,
		"trim": _slice_trim,
		"skip_empty": _slice_skip_empty,
		"chroma": _slice_chroma,
	}
	if _slice_chroma:
		var c := _slicer_chroma_color.color
		opts["chroma_r"] = int(roundf(c.r * 255.0))
		opts["chroma_g"] = int(roundf(c.g * 255.0))
		opts["chroma_b"] = int(roundf(c.b * 255.0))
		opts["chroma_tol"] = _slicer_chroma_tol.value
	if not _slicer_col_lines.is_empty():
		opts["col_lines"] = _slicer_col_lines
	if not _slicer_row_lines.is_empty():
		opts["row_lines"] = _slicer_row_lines
	if _sheet_preview != null and _sheet_preview.selected_cell >= 0:
		opts["only_cell"] = _sheet_preview.selected_cell
	return opts

## §8's `N cells detected · M non-empty` readout, and the overlay behind it --
## both from `as_slice_preview`, the engine's real detection pass (the same
## crop, chroma key and alpha>8 `isBlank` the slice itself runs).
func _refresh_slicer_summary() -> void:
	if _slicer_summary == null or _slice_btn == null:
		return
	if not _sheet_loaded:
		_slicer_summary.text = "Choose a sheet, then set the grid. Slicing is non-destructive; the sheet stays loaded for a re-slice."
		_slice_btn.text = "Slice"
		_slice_btn.disabled = true
		_slice_btn.tooltip_text = "Choose a sprite sheet first."
		return
	var p: Dictionary = _bridge.as_slice_preview(_slice_opts())
	if not bool(p.get("ok", false)):
		_slicer_summary.text = String(p.get("error", "preview failed"))
		_sheet_preview.usable = false
		_sheet_preview.queue_redraw()
		_slice_btn.text = "Slice"
		_slice_btn.disabled = true
		_slice_btn.tooltip_text = String(p.get("error", ""))
		return
	var total := int(p.get("total", 0))
	var non_empty := int(p.get("non_empty", 0))
	var usable := bool(p.get("usable", false))
	_sheet_preview.usable = usable
	## A cols/rows/margin/spacing edit reshapes the grid under whatever index
	## was picked -- stale rather than wrong-but-plausible, so it's cleared
	## rather than carried over onto a cell it may no longer point at.
	_sheet_preview.selected_cell = -1
	_sheet_preview.col_x0 = p.get("col_x0", PackedFloat64Array())
	_sheet_preview.col_x1 = p.get("col_x1", PackedFloat64Array())
	_sheet_preview.row_y0 = p.get("row_y0", PackedFloat64Array())
	_sheet_preview.row_y1 = p.get("row_y1", PackedFloat64Array())
	## AS-17: the undisplaced division lines -- a dragged line's handle draws
	## and hit-tests against these, not the gutter-narrowed cell edges above.
	_sheet_preview.col_lines_px = p.get("col_lines_px", PackedFloat64Array())
	_sheet_preview.row_lines_px = p.get("row_lines_px", PackedFloat64Array())
	var blanks: Dictionary = {}
	for i in p.get("blank", PackedInt32Array()):
		blanks[int(i)] = true
	_sheet_preview.blank_cells = blanks
	_sheet_preview.queue_redraw()
	if not usable:
		_slicer_summary.text = "Grid too dense — reduce columns/rows or spacing."
		_slice_btn.text = "Slice"
		_slice_btn.disabled = true
		_slice_btn.tooltip_text = "The cells would have zero or negative size."
		return
	var will_add := non_empty if _slice_skip_empty else total
	_slicer_summary.text = "%d cells detected · %d non-empty%s. Slicing is non-destructive; the sheet stays loaded." % [
		total, non_empty,
		("  ·  %d skipped" % (total - non_empty)) if _slice_skip_empty and total > non_empty else ""]
	_slice_btn.text = "Slice %d cells" % will_add
	_slice_btn.disabled = will_add <= 0
	_slice_btn.tooltip_text = "Every cell is empty." if will_add <= 0 else ""

## `SheetPreview`'s own margin-handle drag callback (AS-17). Writing straight
## to the SpinBox, rather than to `_slice_opts()`'s state directly, is
## deliberate: `_slicer_number`'s `value_changed` connection already calls
## `_refresh_slicer_summary()` on any edit, spinbox or drag alike, so the
## readout/overlay/Slice-button-count all stay the single source of truth
## this file already had -- dragging the handle is just a second way to move
## the same number the spinbox moves.
func _on_slicer_margin_dragged(new_margin: float) -> void:
	if _slicer_margin != null:
		_slicer_margin.value = new_margin

## `SheetPreview`'s own interior-line-handle drag callback (AS-17). `axis` is
## `"col"`/`"row"`, `index` the line within `_slicer_col_lines`/`row_lines`,
## `sheet_value` the drag's raw sheet-space x/y. Converting that to a fraction
## of the grid rect's own span (`GridRect::inset`'s own `(margin, dim-2*margin)`
## terms -- the same relationship `SheetPreview._margin_handle_sheet_pos()`
## already reads off this window) is the one piece of geometry done here; the
## actual clamp-so-lines-never-cross rule is `move_line`, real engine logic,
## fetched via `as_slicer_move_line` rather than reimplemented.
func _on_slicer_line_dragged(axis: String, index: int, sheet_value: float) -> void:
	if _sheet_image == null:
		return
	var margin: float = _slicer_margin.value
	var dim: float = float(_sheet_image.get_width() if axis == "col" else _sheet_image.get_height())
	var span: float = maxf(1.0, dim - margin * 2.0)
	var frac: float = clampf((sheet_value - margin) / span, 0.0, 1.0)
	var n: int = int(_slicer_cols.value) if axis == "col" else int(_slicer_rows.value)
	var lines: PackedFloat64Array = _slicer_col_lines if axis == "col" else _slicer_row_lines
	if lines.size() != n + 1:
		lines = _bridge.as_uniform_lines(n)
	lines = _bridge.as_slicer_move_line(lines, index, frac)
	if axis == "col":
		_slicer_col_lines = lines
	else:
		_slicer_row_lines = lines
	_refresh_slicer_summary()

## `SheetPreview`'s own click-to-select callback (AS-17). Real now, not
## view-only: `_slice_opts()` reads `_sheet_preview.selected_cell` into
## `only_cell`, so `as_slice_apply` (`slice_target_from`, `lib.rs`) narrows
## the cut to exactly this cell. `index < 0` is a deselect (clicking the same
## cell again) -- the Slice button reverts to the whole-grid count
## `_refresh_slicer_summary()` last computed.
func _on_slicer_cell_selected(index: int) -> void:
	if _slicer_summary == null or _slice_btn == null:
		return
	if index < 0:
		_host.set_status("hint", "selection cleared -- Slice cuts the whole grid again.", "text_faint")
		_refresh_slicer_summary()
		return
	var cols: int = _sheet_preview.col_x0.size()
	if cols <= 0:
		return
	var col := index % cols
	var row := index / cols
	var blank: bool = _sheet_preview.blank_cells.has(index)
	var can_add: bool = not (blank and _slice_skip_empty)
	_host.set_status("hint",
		"cell col %d, row %d %s selected -- Slice cuts only this cell now. Click it again for the whole grid." %
			[col + 1, row + 1, "(empty)" if blank else "(non-empty)"], "text_faint")
	_slice_btn.text = "Slice this cell" if can_add else "Slice"
	_slice_btn.disabled = not can_add
	_slice_btn.tooltip_text = "" if can_add else "The selected cell is empty."

## Only the fields the chosen target actually uses stay enabled -- the
## reference greys nothing, but its own three targets read different inputs
## and leaving all of them live invites filling one the engine will ignore.
func _refresh_slicer_target_controls() -> void:
	if _slicer_target == null:
		return
	var needs: Array = SLICE_TARGETS[_slice_target_index]["needs"]
	_slicer_family.disabled = not needs.has("family")
	for key in _slicer_fill_chips:
		(_slicer_fill_chips[key] as Button).disabled = not needs.has("fill")
	_slicer_name.editable = needs.has("name")
	_slicer_set.editable = needs.has("set")
	if String(SLICE_TARGETS[_slice_target_index]["key"]) == "slot":
		_slicer_target.tooltip_text = ("Cells go to %s." % _focused_uid) if _focused_uid != "" \
			else "No slot is focused — pick one in the grid behind this modal first."

## `addSlices()`: the real slice. Non-destructive, so the modal stays open with
## the sheet still loaded and the user can slice it again differently.
func _on_slice() -> void:
	if not _sheet_loaded:
		return
	var opts := _slice_opts()
	var target: Dictionary = SLICE_TARGETS[_slice_target_index]
	var key := String(target["key"])
	opts["target"] = key
	match key:
		"family":
			## Ruling FP: the Pins category is the Custom family's reserved set, so as a slice's family it is Custom.
			var fk := String(FAMILIES[_slice_family_index]["key"])
			opts["family"] = "custom" if fk == "pins" else fk
			opts["overwrite"] = _slice_overwrite
		"slot":
			if _focused_uid == "":
				_host.set_status("hint", "focus a slot in the grid first", "warn")
				return
			opts["uid"] = _focused_uid
		"new_custom":
			opts["name"] = _slicer_name.text
			opts["set"] = _slicer_set.text
		"per_cell":
			opts["set"] = _slicer_set.text
	var result: Dictionary = _bridge.as_slice_apply(opts)
	if not bool(result.get("ok", false)):
		_host.set_status("hint", String(result.get("error", "slice failed")), "warn")
		return
	var added := int(result.get("added", 0))
	var skipped := int(result.get("skipped_blank", 0))
	var unplaced := int(result.get("unplaced", 0))
	var msg := "sliced %d cell%s" % [added, "" if added == 1 else "s"]
	if skipped > 0:
		msg += " (%d blank skipped)" % skipped
	if unplaced > 0:
		msg += " — %d had nowhere to go" % unplaced
	_dirty = _dirty or added > 0
	_host.set_status("hint", msg, "accent")
	_refresh_grid()
	_refresh_inspector()
	_refresh_rail_counts()
	_refresh_pack_status()
	_refresh_slicer_summary()

## MS-1 S4.5 batch 5 (`S4_INVENTORY.md` section 18.8): an open slicer session no longer holds a swap, because
## `represent_capture()` carries its sheet (the decoded `Image`, a resource, not a node) and every parameter, and the engine's
## own decoded sheet is left loaded (`represent_release()` frees the slicer window WITHOUT `_close_slicer()`, which would drop it).
## Nothing here is unconfirmed any more, so the list is empty; kept as a method so the shell's walk and
## `DccApp._app_quiescent_blockers()` keep asking. A pure query: it never closes the slicer.
func quiescent_blockers() -> Array[String]:
	return []

## MS-1 S4.5: what the user set, read BEFORE the swap unmounts anything. Library: the view (a family, a collection, the
## unassigned imports or a pinned list), the search text and sort, the grid zoom, batch selection (the mode and the selected
## uids), the focused slot and its preview variant, the preview backdrop, the phone's pane, the grid's scroll, and the pack
## fields (committed first, as their own focus loss commits them: typed text is never lost). Slicer: whether it is open and
## every parameter it holds (the sheet image, its readout, the dragged lines, the grid numbers, the toggles, the key colour and
## tolerance, the target, the family, the fill mode, the new name and the set), which a close would have dropped. Not carried:
## the sheet preview's pan and zoom (it reopens fit-to-view). `_dirty` is carried: it is the unsaved-changes flag. A bag holds no node.
func represent_capture() -> Dictionary:
	_commit_pack_info()
	var sw := 1
	for i in PREVIEW_SWATCHES.size():
		if String(PREVIEW_SWATCHES[i]["mode"]) == _preview_bg and (PREVIEW_SWATCHES[i]["color"] as Color).is_equal_approx(_preview_color):
			sw = i
	var slicer_open: bool = _slicer != null and is_instance_valid(_slicer) and _slicer.visible
	return {
		"open": visible, "family": _current_family, "collection": _current_collection, "unassigned": _current_unassigned,
		"pinned": _current_pinned, "search": _search_text, "sort": _sort_mode, "cell_px": _cell_px,
		"select_mode": _select_mode, "selected": _selected.duplicate(), "last_index": _last_index,
		"focused": _focused_uid, "preview_index": _preview_index, "swatch": sw, "phone_pane": _phone_pane if _phone else "",
		"dirty": _dirty, "scroll": WindowRepresent.scroll_value(_grid),
		"slicer": {
			"open": slicer_open, "image": _sheet_image, "loaded": _sheet_loaded,
			"readout": _sheet_readout.text if _sheet_readout != null else "",
			"cell": _sheet_preview.selected_cell if _sheet_preview != null else -1,
			"col_lines": _slicer_col_lines, "row_lines": _slicer_row_lines,
			"cols": _slicer_cols.value, "rows": _slicer_rows.value, "margin": _slicer_margin.value, "spacing": _slicer_spacing.value,
			"trim": _slice_trim, "skip": _slice_skip_empty, "chroma": _slice_chroma, "key": _slicer_chroma_color.color,
			"tol": _slicer_chroma_tol.value, "target": _slice_target_index, "family_index": _slice_family_index,
			"overwrite": _slice_overwrite, "name": _slicer_name.text, "set": _slicer_set.text,
		},
	}

## Called by `DccApp._represent_windows()` on the OLD instance just before it is freed. The slicer is parented to the SHELL
## (PH-12, `_build_slicer_modal()`), not to this window, so freeing the library would strand it and a second one would stack per
## swap; it is freed here instead. Never through `_close_slicer()`, which drops the engine's decoded sheet: the new slicer
## takes the sheet over through the bag.
func represent_release() -> void:
	if _slicer != null and is_instance_valid(_slicer):
		_slicer.hide()
		_slicer.free()
		_slicer = null

## On the NEW window, after the mount: opens when it was open (`open()` pops the window in the class's own form), restores the
## view and its state, then the slicer. A closed library keeps the view it was last on, as the old instance did.
func represent_restore(bag: Dictionary) -> void:
	if bool(bag["open"]):
		open()
	if bool(bag["unassigned"]):
		_select_unassigned()
	elif String(bag["collection"]) != "":
		_select_collection(String(bag["collection"]))
	elif String(bag["pinned"]) != "":
		_select_pinned(String(bag["pinned"]))
	elif String(bag["family"]) != "":
		_select_family(String(bag["family"]))
	_search_text = String(bag["search"])
	_search_edit.text = _search_text
	_sort_mode = int(bag["sort"])
	_sort_button.select(_sort_mode)
	_cell_px = float(bag["cell_px"])
	_zoom_slider.set_value_no_signal(_cell_px)
	_pick_preview_bg(int(bag["swatch"]))
	_refresh_grid()
	_select_mode = bool(bag["select_mode"])
	_selected = (bag["selected"] as Dictionary).duplicate()
	_last_index = int(bag["last_index"])
	_focused_uid = String(bag["focused"])
	_preview_index = int(bag["preview_index"])
	_refresh_selection_visuals()
	_refresh_inspector()
	_refresh_import_button()
	_dirty = bool(bag["dirty"])
	## The phone's pane: the one it was on; coming from a class with no panes, the slot's pane when a slot is focused, else the
	## slots (`_select_family()` already moved it to the slots).
	var pane := String(bag["phone_pane"])
	if pane == "":
		pane = "slot" if _focused_uid != "" else "slots"
	_show_phone_pane(pane)
	_represent_slicer(bag["slicer"])
	if bool(bag["open"]):
		await WindowRepresent.restore_scroll(_grid, int(bag["scroll"]))

## The slicer's share of `represent_restore()`: the parameters first (so the summary the sheet's load refreshes describes them),
## then the sheet, then the window. The engine's decoded sheet is still loaded when `loaded` is true (see `represent_release()`).
func _represent_slicer(sb: Dictionary) -> void:
	_slicer_cols.set_value_no_signal(float(sb["cols"]))
	_slicer_rows.set_value_no_signal(float(sb["rows"]))
	_slicer_margin.set_value_no_signal(float(sb["margin"]))
	_slicer_spacing.set_value_no_signal(float(sb["spacing"]))
	_slicer_trim.button_pressed = bool(sb["trim"])
	_slicer_skip.button_pressed = bool(sb["skip"])
	_slicer_chroma.button_pressed = bool(sb["chroma"])
	_slicer_chroma_color.color = sb["key"]
	_slicer_chroma_tol.set_value_no_signal(float(sb["tol"]))
	_slice_target_index = int(sb["target"])
	_slicer_target.select(_slice_target_index)
	_slice_family_index = int(sb["family_index"])
	_slicer_family.select(_slice_family_index)
	_set_fill(bool(sb["overwrite"]))
	_slicer_name.text = String(sb["name"])
	_slicer_set.text = String(sb["set"])
	if sb["image"] != null:
		_sheet_image = sb["image"]
		_sheet_loaded = bool(sb["loaded"])
		_sheet_preview.img_tex = ImageTexture.create_from_image(_sheet_image)
		_sheet_preview.reset_view()
		_sheet_preview.selected_cell = int(sb["cell"])
		_sheet_readout.text = String(sb["readout"])
	_slicer_col_lines = sb["col_lines"]
	_slicer_row_lines = sb["row_lines"]
	_refresh_slicer_summary()
	## After the summary: it clears the picked cell, because a grid edit makes the index stale (`_refresh_slicer_summary()`).
	## Here the grid is the one the cell was picked on, so the pick is put back (a probe run with this block removed reads -1).
	if sb["image"] != null:
		_sheet_preview.selected_cell = int(sb["cell"])
		_sheet_preview.queue_redraw()
	if bool(sb["open"]):
		_open_slicer()
