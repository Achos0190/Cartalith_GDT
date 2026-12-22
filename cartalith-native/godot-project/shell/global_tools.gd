extends RefCounted
class_name GlobalTools

## §4.5.1's Measure and Region select -- present in every domain, so unlike
## Sculpt/Settlement/Way/Label etc. they have no single domain workspace to
## own their wiring. Built once here and installed by `DccApp`, rather than
## duplicated into all five workspace files or grafted onto whichever domain
## happened to be built first.
##
## Pan/zoom, §4.5.1's third global tool, needs no entry here: it is "always
## available as a modifier" (`viewport_host.gd`'s camera code), never armed,
## so it was never a candidate for this file.
##
## ## 2026-08-24: Measure grew six modes
##
## `design/Cartalith Measurement Toolbar.dc.html` landed and turned the single
## ruler this file used to own into a mode group -- Distance · Bearing · Area ·
## Radius · Cross-section · Δ vertical, with the tool group in the options bar
## (`tool_bar.gd`), the cross-section in a bottom strip (`section_strip.gd`)
## and the readouts in the right dock (`right_dock.gd`). The engine half is
## `measure_bridge.rs`; this file is the interaction model that drives it.
##
## **The interaction decisions the old version recorded all survive**, and are
## restated below where they now apply to six modes rather than one:
##
## - Measure still has **no commit**. A reading persists until it is cleared
##   or the tool is disarmed; nothing writes to the world.
## - **Escape clears the chain but leaves Measure armed** (§4.5.6 names Measure
##   as one of its three exceptions). Re-measuring is overwhelmingly the next
##   action, so it does not fall through to the default disarm.
## - **Region select is not one of those exceptions**, so its own Escape still
##   performs the plain "disarms back to Inspect" rule after cleaning up.
## - Leaving either tool clears its own on-canvas draft; Region's rect
##   survives in the engine because §4.5.1 names *Send to Data ▸ Export* as
##   what consumes it, reading `region_get()` directly.
##
## One canvas affordance is deliberately **not** built: its `⏎ close` for the
## Area ring. The ring here is *implicitly* closed -- three points already
## measure a triangle and the overlay draws the closing edge -- so there is no
## open/closed state for Enter to change. `⌫ drop last` is built, because
## there is no other way to take back a misplaced point without clearing the
## whole reading.

# -- Measure modes -------------------------------------------------------------

## `max_points == 0` means "unlimited". A click at the cap **starts a fresh
## reading from that point** rather than replacing the last one: replacing is
## indistinguishable from a mis-click, whereas starting over is what a person
## who has finished one two-point reading and clicked somewhere else meant.
const MEASURE_MODES: Array = [
	{"id": "distance", "label": "Distance", "max_points": 0, "closed": false, "needs_world": false,
		"hint": "Multi-segment ruler: click to add a point, ⌫ drops the last, Esc clears the chain."},
	{"id": "bearing", "label": "Bearing", "max_points": 2, "closed": false, "needs_world": false,
		"hint": "Two points: compass bearing and its reciprocal, on the map's own convention (0° = north, clockwise)."},
	{"id": "area", "label": "Area", "max_points": 0, "closed": true, "needs_world": true,
		"hint": "A closed ring: projected and true-surface area, perimeter, centroid, and the water inside it subtracted."},
	{"id": "radius", "label": "Radius", "max_points": 2, "closed": false, "needs_world": true,
		"hint": "Centre then rim: radius, diameter, circumference and enclosed area."},
	{"id": "section", "label": "Cross-section", "max_points": 2, "closed": false, "needs_world": true,
		"hint": "A→B: the elevation profile and its sampled fields, in the strip under the map."},
	{"id": "vertical", "label": "Δ vertical", "max_points": 2, "closed": false, "needs_world": true,
		"hint": "Two points: vertical difference, 3D distance, grade and angle."},
]

## The canvas's CROSS-SECTION row. Every one of these reads a field the
## engine already returns in **one** `measure_section()` call -- the choice
## only selects what the strip draws under the elevation line, so switching
## channels never re-crosses the boundary.
##
## The canvas's own sixth entry, `Custom ▾`, is not built: there is no
## user-defined field to bind it to.
const SECTION_CHANNELS: Array = [
	{"id": "elevation", "label": "Elevation", "key": "", "unit": "m"},
	{"id": "terrain", "label": "Terrain", "key": "biome", "unit": ""},
	{"id": "climate", "label": "Climate", "key": "rain", "unit": ""},
	{"id": "hydrology", "label": "Hydrology", "key": "flow", "unit": ""},
	{"id": "geology", "label": "Geology", "key": "lithology", "unit": ""},
]

## The active Measure mode: an `id` from `MEASURE_MODES`. Starts on Distance (the
## pre-2026-08-24 single ruler's behaviour). Changed only by `set_measure_mode`
## and `recall_measurement`.
static var _measure_mode := "distance"
## Which `SECTION_CHANNELS` id the cross-section strip draws under the elevation
## line. Display-only: changing it re-draws from `_section_result`, never re-queries.
static var _section_channel := "elevation"
## Sample count handed to `measure_section()`. 512 is a default whose source is
## not recorded in this file (intent unverified); the Samples slider clamps it
## to 32..1024 in `set_section_samples`.
static var _section_samples := 512
## The canvas's own figure is ×4. This starts at ×2 because exaggeration here
## grows the strip rather than narrowing its value window (`section_strip.gd`),
## and ×4 on first use takes most of the map before anyone has asked it to.
## ×4 and ×6 are one drag away.
static var _section_exaggeration := 2.0
## The last `measure_section()` result, kept so a channel or exaggeration
## change re-draws the strip without asking the engine again.
static var _section_result: Dictionary = {}

## The active Measure mode id (read-only accessor; `tool_bar.gd` builds its mode
## row and options from it).
static func measure_mode() -> String:
	return _measure_mode

## The active cross-section channel id (read-only accessor for `tool_bar.gd`).
static func section_channel() -> String:
	return _section_channel

## The requested cross-section sample count, 32..1024 (read-only accessor for
## `tool_bar.gd`'s Samples slider).
static func section_samples() -> int:
	return _section_samples

## The strip's vertical exaggeration factor (read-only accessor for
## `tool_bar.gd`'s slider).
static func section_exaggeration() -> float:
	return _section_exaggeration

## Registers Measure's and Region's click/drag/release/escape/backspace handlers
## with `app` and hooks `tool_armed`. Call once, from `DccApp`; calling twice would
## connect `_on_armed` twice (not guarded here). Handlers capture `app`, since this
## class holds no instance.
static func install(app) -> void:
	app.register_tool_click_handler("measure", func(gx, gy): _measure_click(app, gx, gy))
	app.register_tool_escape_handler("measure", func(): _measure_escape(app))
	app.register_tool_backspace_handler("measure", func(): _measure_drop_last(app))
	app.tool_armed.connect(func(id: String): _on_armed(app, id))

	## Edit-from-context: the Move row's destination click (`element_rows`, `_begin_move`).
	app.register_tool_click_handler(MOVE_TOOL, func(gx, gy): _move_click(app, gx, gy))
	app.register_tool_escape_handler(MOVE_TOOL, func(): _move_target = {})

	app.register_tool_drag_handler("region", func(gx, gy): _region_drag(app, gx, gy))
	app.register_tool_release_handler("region", func(gx, gy, valid): _region_release(app, gx, gy, valid))
	app.register_tool_escape_handler("region", func(): _region_escape(app))

## MS-5 (`MOBILE_SHELL_PROPOSAL.md` section 2.1, "Long-press on the map ... the card leads with four to six actions
## for the current domain"): puts `row` into the phone peek sheet's chip row at rank `n` when the press landed on
## **empty ground** (`req["hits"]` empty), and returns `row` either way. `PhoneMenu._rebuild_peek_chip_row()` sorts
## rows that carry `chip` ahead of the rest, so each domain's provider names its lead verbs here and the sheet
## needs no per-domain table. On a press that hit something, the verbs are NOT promoted: the hit's own rows
## (Edit label, Open note, Inspect river) are what that press was for, and the SM-4 story chips (ranks 1 to 4)
## keep their places. Never changes the row's callable or its place in the half-detent list.
static func lead_chip(row: Dictionary, n: int, req: Dictionary) -> Dictionary:
	if (req.get("hits", []) as Array).is_empty():
		row["chip"] = n
	return row


## `MAP_CONTEXT_SCOPE.md` CM-1's provider contract (`context_broker.gd`'s own
## header has it). Static, like everything here: this class has no instance,
## so the broker passes `app`.
##
## **Since CM-2, the rows that belong to no single domain** (§4.1's *Go /
## measure* and *Info*), in every domain, on the card only
## (`ContextBroker.card_form`: the phone's sheet is still CM-1's, and CM-5
## owns it). Each calls something the shell already had:
##
##   Centre view here     `ViewportHost.move_view_to` -- CX-01's own Move
##                        viewer to, at a cell instead of a settlement
##   Measure from here    `measure_from()` below: arms Measure through
##                        `app.arm_tool` (the TOOLS path) in Distance mode and
##                        places the first point with `_measure_click`, the
##                        same function a map click runs
##   Copy coordinate ▸    `DisplayServer.clipboard_set` over `world_crs()`:
##                        project km (the frame's own X east, Y south), and the
##                        row's latitude. Longitude is not modelled
##                        (`world_workspace.gd::_build_crs` says so), so no
##                        longitude is offered
##
## **Since CM-5, these two plain rows are no longer withheld from the
## phone.** They were withheld because CM-1's phone `PopupMenu` was the only
## presenter and could not show a §4.1-shaped row at all; CM-5 gives the
## phone its own peek/half sheet (`context_broker.gd::_present_phone()`),
## which draws a plain action row exactly as the desktop card does. Only
## `Copy coordinate ▸` stays off the phone -- it carries `children` (a real
## submenu), which `_present_phone()`'s own filter still strips there, the
## same reason it always has.
##
## Not here: §4.1's *Pin sample here* -- **now built** (CM-5's sample pin,
## `map_overlay.gd::_sample_pin`), but it is not a card ROW: the pin drops on
## the hold itself, before the card exists to offer a row for it, so there is
## nothing left for this function to add. *Cross-section from here* is
## WORLD's (§4.3), in `world_workspace.gd`, over `measure_from()`.
static func context_actions(app, req: Dictionary) -> Array:
	if app.bridge == null or not app.bridge.has_world:
		return []
	var gx := float(req.get("gx", 0.0))
	var gy := float(req.get("gy", 0.0))
	var rows: Array = [
		{"id": "global.centre", "label": "Centre view here", "section": "go", "enabled": true,
			"callable": func() -> void: app.viewport.move_view_to(gx, gy)},
		{"id": "global.measure_from", "label": "Measure from here", "section": "go", "enabled": true,
			"callable": func() -> void: measure_from(app, "distance", gx, gy)},
	]
	var copy := _coordinate_rows(app, gx, gy)
	if not copy.is_empty():
		rows.append({"id": "global.copy_coordinate", "label": "Copy coordinate", "section": "info",
			"enabled": true, "children": copy})
	rows.append_array(element_rows(app, req))
	return rows

# ===========================================================================
# Edit any map element from its context (`EDIT_FROM_CONTEXT_AUDIT.md`; Rulings EI, EL, EO)
# ===========================================================================

## The pseudo-tool a Move row arms: its one map click is the destination. A tap tool
## (`DccApp.tool_kind`), so a touch drag still pans and the click lands where the finger lifts.
const MOVE_TOOL := "move_element"

## What the next `MOVE_TOOL` click moves: `{kind: "label"|"icon"|"poi", id: int, name: String}`, or `{}` when
## nothing is pending. Cleared by the click, by Escape and by `_begin_move` replacing it.
static var _move_target: Dictionary = {}

## **The one provider of the element rows every domain asks** (audit, structural gap 1). A map hit is
## domain-independent, and until this function its verbs were written once per domain, so a settlement,
## landmark, label or icon had verbs in one domain and none in the others. Each row below calls a path
## that already existed (`civ_edit_settlement`, `landmark_set_user_name`, `label_set`, `label_move`,
## `icon_move`, `app.open_vault`, the Place editor's confirm) and reimplements none of them; a domain
## that already carries the same verb in its own provider (CIVIL's Edit / Delete / Open note on a
## settlement, CARTO's Edit text / Delete on a label and Delete on an icon) is not given a second copy.
##
## Only the **first** hit of each kind gets rows, the rule every provider follows; Select > narrows the
## request to reach another. `tap` on a row names the chip it becomes when a touch tap selects the element
## (Ruling EO, `tap_chips`): a chip is the card's own row, never a second set.
##
## **Not rows, by design:** way, region, conflict, journey-marker and colour-mark picks (the audit files
## them: a way has no name setter, the others have no hit). A label and an icon carry a Note row since Ruling
## EQ item 2 (2026-11-11): `SAVEFILE_COMPAT.md` 13.3.4's kinds gained `label` and `icon`, each filed by its
## cell (`vault_label_entity_id`, `vault_icon_entity_id`); a Move re-points the note with the item.
static func element_rows(app, req: Dictionary) -> Array:
	var rows: Array = []
	var bridge = app.bridge
	var domain := String(req.get("domain", ""))
	var first := {}
	for h in req.get("hits", []):
		var k := String((h as Dictionary).get("kind", ""))
		if not first.has(k):
			first[k] = h
	if first.has("settlement"):
		var si := int((first["settlement"] as Dictionary)["id"])
		var all: Array = bridge.settlements()
		if si >= 0 and si < all.size():
			rows.append_array(_settlement_rows(app, domain, si, all[si]))
	if first.has("landmark"):
		rows.append_array(_landmark_rows(app, int((first["landmark"] as Dictionary)["id"])))
	if first.has("label"):
		var h: Dictionary = first["label"]
		rows.append_array(_label_rows(app, domain, int(h["id"]), String(h.get("label", ""))))
	if first.has("icon"):
		var h2: Dictionary = first["icon"]
		rows.append_array(_icon_rows(app, domain, int(h2["id"]), String(h2.get("label", "icon"))))
	if first.has("poi"):
		var h3: Dictionary = first["poi"]
		rows.append_array(_poi_rows(app, int(h3["id"]), String(h3.get("label", ""))))
	return rows

## A one-field rename prompt: `DccWidgets.prompt` hosted on the app (so the phone form is the protocol's own);
## `on_submit(trimmed_text)` runs only for a non-empty answer.
static func rename_prompt(app, title: String, initial: String, on_submit: Callable) -> void:
	DccWidgets.prompt(app, title, "Name", initial, "Rename", on_submit)

## Settlement rows. **Rename** in every domain (CIVIL's Edit opens the whole Place editor; this is the one
## field); in WORLD and CARTO also Edit and Delete (the Place editor's own confirm), which CIVIL's
## provider already carries (`civ.edit`, `civ.delete`). There is no note row here (Ruling FJ): the card's one `note.open` row
## (`ContextNote.card_rows`) is every domain's, so a note is never offered twice. Move: the engine has no settlement
## relocation (`civ_edit_settlement`'s keys are name, kind, faction, population, specialisation, history, age,
## walls), so none is offered: filed, not invented.
static func _settlement_rows(app, domain: String, si: int, s: Dictionary) -> Array:
	var rows: Array = []
	var nm := String(s.get("name", "(unnamed)"))
	rows.append({"id": "el.settlement_rename", "label": "Rename %s…" % nm, "section": "object", "enabled": true,
		"tap": "Rename", "callable": func() -> void:
			rename_prompt(app, "Rename place", nm, func(t: String) -> void:
				if app.bridge.civ_edit_settlement(si, {"name": t}):
					app.place_editor_window.place_changed.emit()
					app.set_status("hint", "Renamed %s to %s" % [nm, t], "text_ghost")
				else:
					app.set_status("hint", "Rename refused.", "accent"))})
	## F26 / Ruling GL item 4: a city-state's card offers its sphere's promotion, in every domain (one undo step).
	var sp: Dictionary = app.bridge.civ_settlement_sphere(si)
	if String(sp.get("role", "")) == "seat":
		rows.append({"id": "el.sphere_promote", "label": "Make this sphere a faction", "section": "object", "enabled": true,
			"tap": "Faction", "callable": func() -> void: app.promote_sphere(si)})
	if domain == "civilization":
		return rows
	rows.append({"id": "el.settlement_edit", "label": "Edit %s" % nm, "section": "object", "enabled": true,
		"callable": func() -> void: app.open_place_editor(si)})
	rows.append({"id": "el.settlement_delete", "label": "Delete %s" % nm, "section": "object", "enabled": true,
		"danger": true, "tap": "Delete", "callable": func() -> void: app.place_editor_window.confirm_delete(si)})
	return rows

## Landmark rows (Ruling EI, saved by Ruling EL; Change kind and Restore generated kind by Ruling FD item 3): Rename (the user's own name, replacing the generated one;
## saved with the world), Clear custom name (only while a user name is set; the generated name returns), the
## note (the vault entity id from the landmark's key, as `context_note.gd` binds it) and Select. Move and
## Delete are absent by design: a landmark is generated, not placed by hand.
static func _landmark_rows(app, li: int) -> Array:
	var rows: Array = []
	var lms: Array = app.bridge.landmarks()
	var names: Array = app.bridge.landmark_names()
	if li < 0 or li >= lms.size() or li >= names.size():
		return rows
	var lm: Dictionary = lms[li]
	var nd: Dictionary = names[li]
	var nm := String(nd.get("name", "landmark"))
	var key := String(nd.get("key", "%s@%d,%d" % [String(lm.get("kind", "")), int(lm.get("x", 0)), int(lm.get("y", 0))]))
	## A landmark that is already the selection has its Inspect page redrawn (so it shows the new name) through
	## `refresh_shown()`, NOT `select()`: a tap now selects the element it chips, and `select()` ends in
	## `_show_on_phone()`, which opened the phone's right sheet over the map after every rename.
	var after := func() -> void:
		if String(app.selection.get("kind", "")) == "landmark" and int(app.selection.get("id", -1)) == li \
				and app.right_dock_ctrl != null:
			app.right_dock_ctrl.refresh_shown()
		if app.viewport != null and app.viewport.has_method("refresh_annotations"):
			app.viewport.refresh_annotations()
	rows.append({"id": "el.landmark_rename", "label": "Rename %s…" % nm, "section": "object", "enabled": true,
		"tap": "Rename", "callable": func() -> void:
			rename_prompt(app, "Rename landmark", nm, func(t: String) -> void:
				if app.bridge.landmark_set_user_name(key, t):
					app.set_status("hint", "Landmark named %s (saved with the world)" % t, "text_ghost")
					after.call()
				else:
					app.set_status("hint", "Rename refused: that landmark is no longer placed.", "accent"))})
	if String(nd.get("source", "")) == "user":
		rows.append({"id": "el.landmark_clear_name", "label": "Clear custom name", "section": "object",
			"enabled": true, "callable": func() -> void:
				if app.bridge.landmark_set_user_name(key, ""):
					app.set_status("hint", "Custom name cleared", "text_ghost")
					after.call()})
	## Ruling FD item 3: Change kind reopens the SAME pin palette (change mode) for a generated landmark, and Restore
	## generated kind clears the user's choice. Both are display-only: the landmark's generation data never moves. One undo
	## step each (`landmark_set_kind_override`).
	rows.append({"id": "el.landmark_kind", "label": "Change kind…", "section": "object", "enabled": true,
		"callable": func() -> void: app.begin_landmark_kind_change(li)})
	if lm.has("kind_override"):
		rows.append({"id": "el.landmark_kind_restore", "label": "Restore generated kind", "section": "object",
			"enabled": true, "callable": func() -> void:
				if app.bridge.landmark_set_kind_override(key, ""):
					app.set_status("hint", "Restored the generated kind · Edit > Undo puts your choice back", "text_ghost")
					after.call()})
	rows.append({"id": "el.landmark_select", "label": "Select %s" % nm, "section": "info", "enabled": true,
		"callable": func() -> void: app.select("landmark", li)})
	## Phone only (2026-12-06, Ruling IW's drive found it): the phone had no way to the causal chain. A tap's chips hide the
	## right sheet the tap's selection opened (`DccApp._on_element_tapped`, Ruling EO) and the hold card listed verbs only,
	## while desktop and tablet show the right dock's Landmark section (Kind, Class, "Why it is here") beside the map. This
	## row, first on the hold card, names the kind, the class and the chain's cause, and opens that same section in the
	## phone's right sheet (`RightDock._build_landmark`, one definition, its rows at the sheet's own touch sizes). Not a
	## tap chip: Ruling EO's chips are its four verbs. Never on the card forms, whose dock already shows the section.
	if DccTheme.is_phone():
		var chain: Array = Array(lm.get("causal", []))
		var kind_txt := String(lm.get("kind", "")).capitalize()
		if app.right_dock_ctrl != null:
			kind_txt = String(app.right_dock_ctrl._landmark_shown_label(lm))
		var detail := "%s · %s" % [kind_txt, String(lm.get("class", "")).capitalize()]
		## The first link is the cause (`Derived::causal_chain`); the engine recording none is said, never left blank.
		detail += ("\n1. %s" % String(chain[0])) if not chain.is_empty() else "\nThe engine recorded no causal chain for this landmark."
		rows.push_front({"id": "el.landmark_why", "label": "Why it is here ›", "chip_label": "Why it is here", "chip": 0,
			"section": "info", "enabled": true, "detail": detail, "callable": func() -> void:
				app.select("landmark", li)
				if app.has_method("phone_show_right_sheet"):
					app.phone_show_right_sheet()})
	return rows

## Label rows. Rename (the text, through `label_set`) and Move in every domain; Delete in WORLD and CIVIL (CARTO's
## provider carries it). Each is one undo step (`annotation_undo.rs`), so Delete no longer confirms.
static func _label_rows(app, domain: String, idx: int, text: String) -> Array:
	var rows: Array = []
	var t := text if text != "" else "(untitled)"
	rows.append({"id": "el.label_rename", "label": "Rename “%s”…" % t, "section": "object", "enabled": true,
		"tap": "Rename", "callable": func() -> void:
			rename_prompt(app, "Rename label", text, func(nt: String) -> void:
				var r: Dictionary = app.bridge.label_set(idx, {"text": nt})
				if bool(r.get("ok", false)):
					_annotations_changed(app)
					app.set_status("hint", "Label renamed to %s" % nt, "text_ghost")
				else:
					app.set_status("hint", "Rename refused.", "accent"))})
	rows.append({"id": "el.label_move", "label": "Move “%s”" % t, "section": "object", "enabled": true,
		"tap": "Move", "callable": func() -> void: _begin_move(app, "label", idx, t)})
	if domain != "cartography":
		rows.append({"id": "el.label_delete", "label": "Delete label “%s”" % t, "section": "object",
			"enabled": true, "danger": true, "tap": "Delete", "callable": func() -> void:
				## One undo step now (Edit > Undo puts it back where it was), so there is no confirm, as for a way.
				if app.bridge.label_delete(idx):
					_annotations_changed(app)
					app.set_status("hint", "Label deleted · Edit > Undo puts it back", "text_ghost")})
	return rows

## Icon rows: Move in every domain (`icon_move`), Delete in WORLD and CIVIL (CARTO's provider carries it); a
## delete is one undo step and so is not confirmed, for the reason a label's is not.
static func _icon_rows(app, domain: String, idx: int, name: String) -> Array:
	var rows: Array = []
	rows.append({"id": "el.icon_move", "label": "Move icon “%s”" % name, "section": "object", "enabled": true,
		"tap": "Move", "callable": func() -> void: _begin_move(app, "icon", idx, name)})
	if domain != "cartography":
		rows.append({"id": "el.icon_delete", "label": "Delete icon “%s”" % name, "section": "object",
			"enabled": true, "danger": true, "tap": "Delete", "callable": func() -> void:
				if app.bridge.icon_delete(idx):
					_annotations_changed(app)
					app.set_status("hint", "Icon deleted · Edit > Undo puts it back", "text_ghost")})
	rows.append_array(_icon_source_rows(app, idx))
	return rows

## IA leftover (Ruling IK, `MENU_REORGANISATION_PROPOSAL.md` 2.16/2.17): the Icon page's "Show settlement" / "Show landmark"
## (`right_dock.gd::_build_icon`) as a card row, so the card reaches what the dock does. Only a GENERATED icon of the two
## families whose placement copies a source's own cell (PLACES = a settlement, POI = a landmark,
## `icon_bridge/generate.rs::icon_candidates`) can be traced back, by the `floori` cell it stands on, exactly as the dock
## finds it; a hand-placed icon, a scatter icon, or a source that is gone gives NO row (never a row that selects a guess).
## Runs the one selection path (`app.select`), like the dock's button. The row is in the INFO section beside the other
## "Select" rows.
static func _icon_source_rows(app, idx: int) -> Array:
	var rows: Array = []
	var ic: Dictionary = app.bridge.icon_get(idx)
	if ic.is_empty() or String(ic.get("origin", "")) != "generated":
		return rows
	var gx := floori(float(ic.get("x", 0.0)))
	var gy := floori(float(ic.get("y", 0.0)))
	match String(ic.get("family", "")):
		"settlement":
			var sets: Array = app.bridge.settlements()
			for i in sets.size():
				if int((sets[i] as Dictionary).get("x", -1)) == gx and int((sets[i] as Dictionary).get("y", -1)) == gy:
					rows.append({"id": "el.icon_show_settlement", "label": "Show settlement", "section": "info",
						"enabled": true, "callable": func() -> void: app.select("settlement", i)})
					break
		"poi":
			var lms: Array = app.bridge.landmarks()
			for i in lms.size():
				if int((lms[i] as Dictionary).get("x", -1)) == gx and int((lms[i] as Dictionary).get("y", -1)) == gy:
					rows.append({"id": "el.icon_show_landmark", "label": "Show landmark", "section": "info",
						"enabled": true, "callable": func() -> void: app.select("landmark", i)})
					break
	return rows

## Point-of-interest rows (Ruling EW item 4, CL-11), the same in every domain: **Rename** (`poi_rename`), **Move**
## (`poi_move`, the Move destination click), **Change kind** (reopens the pin palette in change mode on every form, Ruling FD
## PP-4 and PP-6; the phone's twelve-kind sheet is gone), **Delete**
## and the Note row. Each edit is one undo step in the annotation ledger (`annotation_undo.rs`), so Delete does not
## confirm, for the reason a label's and an icon's do not. A POI is the user's own mark, so no domain's provider carries
## these verbs for it: they are here for all three.
static func _poi_rows(app, idx: int, name: String) -> Array:
	var rows: Array = []
	var pd: Dictionary = app.bridge.poi_get(idx)
	if pd.is_empty():
		return rows
	var t := name if name != "" else String(pd.get("kind_label", "pin"))
	var nm := String(pd.get("name", ""))
	rows.append({"id": "el.poi_rename", "label": "Rename “%s”…" % t, "section": "object", "enabled": true,
		"tap": "Rename", "callable": func() -> void:
			rename_prompt(app, "Rename pin", nm, func(nt: String) -> void:
				if app.bridge.poi_rename(idx, nt):
					_annotations_changed(app)
					app.set_status("hint", "Renamed to %s" % nt, "text_ghost")
				else:
					app.set_status("hint", "Rename refused.", "accent"))})
	rows.append({"id": "el.poi_move", "label": "Move “%s”" % t, "section": "object", "enabled": true,
		"tap": "Move", "callable": func() -> void: _begin_move(app, "poi", idx, t)})
	## Ruling FD (PP-4, PP-6): Change kind reopens the pin palette in change mode (every pin name, a free-text kind): one row, no
	## submenu, on every form. On the desktop and tablet the palette is the right dock's Pins section; on the phone it is the
	## phone tool sheet's body, opened at half. The pick is `poi_set_kind` / `poi_set_free_kind`, one undo step.
	rows.append({"id": "el.poi_kind", "label": "Change kind…", "section": "object", "enabled": true,
		"callable": func() -> void: app.begin_pin_change(idx)})
	rows.append({"id": "el.poi_delete", "label": "Delete “%s”" % t, "section": "object", "enabled": true,
		"danger": true, "tap": "Delete", "callable": func() -> void:
			if app.bridge.poi_delete(idx):
				_annotations_changed(app)
				app.set_status("hint", "Pin deleted · Edit ▸ Undo puts it back", "text_ghost")})
	return rows

## Redraws the annotation layers and tells every workspace that lists them (`on_annotations_changed`).
static func _annotations_changed(app) -> void:
	if app.viewport != null:
		app.viewport.refresh_annotations()
	## A selected label or icon (Context panel page, header) re-reads what a rename or move just changed.
	if app.right_dock_ctrl != null and String(app.selection.get("kind", "")) in ["label", "icon", "poi"]:
		app.right_dock_ctrl.refresh_shown()
	for ws in app._workspaces:
		if ws.has_method("on_annotations_changed"):
			ws.on_annotations_changed()

## Arms the Move destination click for one label or icon and says so on the status line.
static func _begin_move(app, kind: String, id: int, name: String) -> void:
	_move_target = {"kind": kind, "id": id, "name": name}
	app.arm_tool(MOVE_TOOL)
	app.set_status("hint", "Move “%s”: click the new spot (Esc cancels)" % name, "text_ghost")

## The Move destination click: moves the pending label or icon through its own engine call, redraws, and
## hands the map back to Inspect. A refused move (off the grid) says so and keeps the tool armed.
static func _move_click(app, gx: float, gy: float) -> void:
	if _move_target.is_empty():
		app.arm_tool("inspect")
		return
	var kind := String(_move_target["kind"])
	var id := int(_move_target["id"])
	var ok: bool = app.bridge.label_move(id, gx, gy) if kind == "label" \
		else (app.bridge.poi_move(id, gx, gy) if kind == "poi" else app.bridge.icon_move(id, gx, gy))
	if not ok:
		app.set_status("hint", "Cannot move there. Click a spot on the map.", "accent")
		return
	var nm := String(_move_target["name"])
	_move_target = {}
	_annotations_changed(app)
	app.arm_tool("inspect")
	app.set_status("hint", "Moved “%s”" % nm, "text_ghost")

## The Copy coordinate ▸ submenu. Empty when the engine reports no frame.
static func _coordinate_rows(app, gx: float, gy: float) -> Array:
	var crs: Dictionary = app.bridge.world_crs()
	var out: Array = []
	if crs.has("cell_km") and float(crs["cell_km"]) > 0.0:
		var k := float(crs["cell_km"])
		var km := "%s E · %s S" % [DccUnits.format(gx * k, 1), DccUnits.format(gy * k, 1)]
		out.append({"id": "global.copy_km", "label": km + "  (map)", "enabled": true,
			"callable": func() -> void: _copy(app, km)})
	if crs.has("lat_n") and crs.has("deg_per_row"):
		var lat := float(crs["lat_n"]) - gy * float(crs["deg_per_row"])
		var lat_text := "%.2f° %s" % [absf(lat), "N" if lat >= 0.0 else "S"]
		out.append({"id": "global.copy_lat", "label": lat_text + "  (latitude, world CRS)", "enabled": true,
			"callable": func() -> void: _copy(app, lat_text)})
	return out

## `MAP_CONTEXT_SCOPE.md` CM-3's ring cardinals (§5.1): global and identical
## in every domain -- `context_broker.gd::ring_collect` merges this with each
## workspace's own `ring_slots(req)` diagonals into the 8-slot compass. `req`
## is `ContextBroker.ring_domain_req()`'s shape: `domain`, `armed_tool`,
## `finalized` -- no `hits`, no `gx`/`gy` (the ring arms a tool; it never acts
## on a picked object).
static func ring_cardinals(app, req: Dictionary) -> Dictionary:
	var finalized := bool(req.get("finalized", false))
	var armed := String(req.get("armed_tool", ""))
	var out := {}
	out["N"] = {"label": "Inspect", "glyph": "tool_inspect", "shortcut": DccTheme.key_hint("V"),
		"armed": armed == "inspect", "enabled": true,
		"callable": func() -> void: app.arm_tool("inspect")}
	out["E"] = {"label": "Measure", "glyph": "tool_measure", "shortcut": DccTheme.key_hint("M"),
		"armed": armed == "measure", "enabled": true, "children": _measure_ring_children(app)}
	out["W"] = {"label": "Region", "glyph": "tool_region", "shortcut": DccTheme.key_hint("R"),
		"armed": armed == "region", "enabled": true,
		"callable": func() -> void: app.arm_tool("region")}
	## Undo (S). `undo_stats()`'s own `label` is a peek at what the NEXT
	## `undo_last()` would undo, not a side effect -- see that function's own
	## doc comment in `engine_bridge.gd` ("depth, max_steps, ... label").
	## `can_undo_any()` and `undo_target_label()`, not the height stack's depth: a label, icon or landmark-name
	## edit is an undo step with no height snapshot behind it, and the ring's Undo must offer it.
	var can_undo: bool = app.can_undo_any() if app.bridge != null else false
	var undo_label: String = app.undo_target_label() if app.bridge != null else ""
	var depth := 1 if can_undo else 0
	var undo_row := {"glyph": "sym:undo", "shortcut": DccTheme.key_hint("Ctrl+Z"), "armed": false}
	if depth <= 0:
		undo_row["label"] = "Undo"
		undo_row["enabled"] = false
		undo_row["reason"] = "nothing to undo"
	else:
		undo_row["label"] = ("Undo %s" % undo_label.to_lower()) if not undo_label.is_empty() else "Undo"
		undo_row["enabled"] = true
		undo_row["callable"] = func() -> void: app.undo_last()
	## §5.2 rule 1's lock list is Inspect / Measure / Region select / Label /
	## Icon -- Undo is not on it, so it greys when the world is finalized too,
	## same as every domain diagonal.
	if finalized and depth > 0:
		undo_row["enabled"] = false
		undo_row["reason"] = "world finalized"
	out["S"] = undo_row
	return out

## Measure ▸'s sub-ring: every mode `MEASURE_MODES` defines, armed through
## `set_measure_mode()` -- the same function the Measure tool row's own mode
## picker calls -- with no point placed (the ring arms a mode; it does not
## click one in).
static func _measure_ring_children(app) -> Array:
	var out: Array = []
	for m in MEASURE_MODES:
		var d: Dictionary = m
		var id := String(d["id"])
		out.append({"label": String(d["label"]), "callable": func() -> void: set_measure_mode(app, id)})
	return out

## Puts `text` on the OS clipboard and says so in the status line. Used by the
## Copy coordinate submenu rows.
static func _copy(app, text: String) -> void:
	DisplayServer.clipboard_set(text)
	app.set_status("hint", "Copied %s" % text, "text_ghost")

## A measurement that starts at a point: Measure armed through `app.arm_tool`
## in `mode`, its chain reset, and `(gx, gy)` placed as the first point by
## the same `_measure_click` a map click runs. For the card's *Measure from
## here* and *Cross-section from here* (`MAP_CONTEXT_SCOPE.md` §4.3).
static func measure_from(app, mode: String, gx: float, gy: float) -> void:
	if _measure_mode != mode:
		set_measure_mode(app, mode)
	app.arm_tool("measure")
	## Whether or not arming re-ran `_on_armed`, the reading starts here.
	app.bridge.measure_begin()
	_measure_points = PackedVector2Array()
	_section_result = {}
	if app.section_strip != null:
		app.section_strip.clear()
	_measure_click(app, gx, gy)

# -- Measure ----------------------------------------------------------------

## The chain's own points, tracked here in parallel with the engine: `
## measure_result()`'s `segments` are `{cells, km, bearing_deg}` per leg -- but
## `bearing_deg` is OMITTED for a zero-length leg (and the result's
## `overall_bearing_deg` for fewer than two points or a chain ending on its
## start; `measure_section`'s `bearing_deg` for a zero-length section), so read
## it with `has()` and dash it with its reason, never default it to 0
## (found-bug sweep 2026-10-11, R6/G4; `right_dock.gd::_bearing_text`) -- with
## no positions of their own, so the drawn polyline needs a copy kept where
## the clicks actually land. The five non-Distance modes never touch the
## engine's chain at all -- they are stateless queries over these same points
## (`measure_bridge.rs`'s own "the caller owns the points") -- so this array
## is the single source of truth for every mode.
static var _measure_points: PackedVector2Array = PackedVector2Array()

## The chain as it stands. For `right_dock.gd`'s saved-measurements store,
## which is the one caller that has to keep a reading past the next click:
## `measure_result()`'s segments carry no positions, so the points a
## measurement was taken from exist only here.
##
## Safe to hand out without copying — `PackedVector2Array` is a value type in
## GDScript, so the caller's is already its own and a later click cannot reach
## back into a measurement someone has saved.
static func measure_points() -> PackedVector2Array:
	return _measure_points

## FX-08b: the chain after "Center landmasses" (`DccApp._on_world_turned`); the engine has turned its own.
static func turn_measure(app, turn: Callable) -> void:
	_measure_points = turn.call(_measure_points)
	if app.armed_tool == "measure":
		_push(app)

## Puts a saved measurement back on the map: its mode, and the points it was
## taken from, through the same two entry points a live click uses
## (`measure_begin` / `measure_add_point`) rather than assigning the array and
## leaving the engine's own chain describing the previous reading.
##
## `arm_tool` first, because `_on_armed` resets `_measure_points` and calls
## `measure_begin()` itself — doing it in the other order would clear the
## points this just placed.
static func recall_measurement(app, mode: String, points: PackedVector2Array) -> void:
	_measure_mode = mode
	_section_result = {}
	app.arm_tool("measure")
	app.bridge.measure_begin()
	_measure_points = PackedVector2Array()
	for p in points:
		app.bridge.measure_add_point(p.x, p.y)
		_measure_points.append(p)
	if app.section_strip != null and mode != "section":
		app.section_strip.clear()
	_apply_style(app)
	_push(app)
	_refresh_bar()

## The `MEASURE_MODES` entry for `_measure_mode`; falls back to the first entry
## (Distance) if the id is somehow unknown, so callers never get an empty dict.
static func _mode_meta() -> Dictionary:
	for m in MEASURE_MODES:
		if String((m as Dictionary)["id"]) == _measure_mode:
			return m
	return MEASURE_MODES[0]

## `tool_armed` handler. Arming Measure starts a fresh engine chain and clears the
## drawn points and cross-section; arming Region clears the engine rect and
## marquee; arming anything else tears down Measure's draft overlay and strip.
## (Region's engine rect is cleared on arm, not on disarm, so it survives for
## Export as the header says.)
static func _on_armed(app, id: String) -> void:
	if id == "measure":
		app.bridge.measure_begin()
		_measure_points = PackedVector2Array()
		_section_result = {}
		_apply_style(app)
		_push(app)
	elif id == "region":
		app.bridge.region_clear()
		app.viewport.tool_overlay.set_region(Rect2())
	else:
		## Leaving Measure clears its own on-canvas draft and takes the
		## cross-section strip down with it -- the strip is Measure's, not the
		## viewport's, and leaving it up under an unrelated tool would be a
		## reading with nothing driving it.
		_measure_points = PackedVector2Array()
		_section_result = {}
		app.viewport.tool_overlay.set_measure_points(_measure_points)
		app.viewport.tool_overlay.set_handles([])
		if app.section_strip != null:
			app.section_strip.clear()

## Called by `tool_bar.gd`'s Measure tool row.
static func set_measure_mode(app, id: String) -> void:
	if _measure_mode == id:
		return
	_measure_mode = id
	_measure_points = PackedVector2Array()
	_section_result = {}
	app.bridge.measure_begin()
	app.arm_tool("measure")
	_apply_style(app)
	if app.section_strip != null:
		app.section_strip.clear()
	_push(app)
	_refresh_bar()

## Selects the strip's channel and re-draws from the cached `_section_result`
## (no engine call), then rebuilds the options bar.
static func set_section_channel(app, id: String) -> void:
	_section_channel = id
	if app.section_strip != null and not _section_result.is_empty():
		app.section_strip.show_profile(_section_result, _section_channel, _section_exaggeration)
	_refresh_bar()

## Stores the exaggeration and re-draws the strip from the cached result. Does
## not rebuild the bar: it is called from the slider that is mid-drag.
static func set_section_exaggeration(app, v: float) -> void:
	_section_exaggeration = v
	if app.section_strip != null and not _section_result.is_empty():
		app.section_strip.show_profile(_section_result, _section_channel, _section_exaggeration)

## Stores the requested sample count. Re-sampling is deferred to
## `recompute_section` on the slider's release, matching the `input` vs
## `change` split every generation control in this shell already uses
## (`world_workspace.gd`'s own `tparam()` note): a 1 024-sample re-read per
## drag tick would be a boundary crossing per pixel of slider travel.
static func set_section_samples(_app, n: int) -> void:
	_section_samples = clampi(n, 32, 1024)

## Re-queries the engine at the current sample count (via `_push`); called on
## the Samples slider's release only, never per drag tick.
static func recompute_section(app) -> void:
	_push(app)

## The Clear chip, and `Esc` -- one path so the two cannot diverge.
static func measure_reset(app) -> void:
	_measure_escape(app)

## The bar's own trailing readout: what this mode is waiting for, or what it
## has. Deliberately a sentence about *state*, not a repeat of the numbers --
## those are the right dock's job.
static func measure_status_text() -> String:
	var meta := _mode_meta()
	var need := int(meta.get("max_points", 0))
	var n := _measure_points.size()
	if n == 0:
		return "click the map to start"
	if need > 0 and n < need:
		return "%d of %d points" % [n, need]
	if need == 0 and _measure_mode == "area" and n < 3:
		return "%d of 3 points minimum" % n
	return "%d point%s" % [n, "" if n == 1 else "s"]

## Pushes the mode's draw style (closed ring?, radius in cells for Radius, section
## flag) and the current points to the viewport's tool overlay. Must run after
## any change to `_measure_mode` or `_measure_points` or the overlay is stale.
static func _apply_style(app) -> void:
	var meta := _mode_meta()
	var radius_cells := 0.0
	if _measure_mode == "radius" and _measure_points.size() >= 2:
		radius_cells = _measure_points[0].distance_to(_measure_points[1])
	app.viewport.tool_overlay.set_measure_style(
		bool(meta.get("closed", false)), radius_cells, _measure_mode == "section")
	app.viewport.tool_overlay.set_measure_points(_measure_points)

## A map click in Measure: at a mode's point cap it restarts the chain from this
## point (see `MEASURE_MODES`), then adds the point to engine and local copy,
## restyles, pushes the reading to the dock and rebuilds the bar. Also the
## first-point path of `measure_from`. Never writes to the world.
static func _measure_click(app, gx: float, gy: float) -> void:
	var cap := int(_mode_meta().get("max_points", 0))
	if cap > 0 and _measure_points.size() >= cap:
		_measure_points = PackedVector2Array()
		app.bridge.measure_begin()
	app.bridge.measure_add_point(gx, gy)
	_measure_points.append(Vector2(gx, gy))
	_apply_style(app)
	_push(app)
	## The bar carries this mode's own "n of m points" state, so it is rebuilt
	## with the reading rather than only on a mode change -- a stale "click the
	## map to start" under five placed points was the first live pass's other
	## finding. Wholesale rebuild, the same discipline the docks use: the bar
	## is a dozen nodes and a map click is never mid-drag on one of them.
	_refresh_bar()

## Backspace: drops the last point and replays the rest into the engine, which
## has no pop. No-op on an empty chain.
static func _measure_drop_last(app) -> void:
	if _measure_points.is_empty():
		return
	_measure_points.remove_at(_measure_points.size() - 1)
	## The engine's own chain has no "pop", so it is replayed. Cheap (a chain
	## is a handful of points) and keeps `measure_result()`'s segments in step
	## with the drawn polyline, which is the only thing that matters here.
	app.bridge.measure_begin()
	for p in _measure_points:
		app.bridge.measure_add_point(p.x, p.y)
	_apply_style(app)
	_push(app)
	_refresh_bar()

## Escape / Clear: clears engine chain, points, cross-section and handles, and
## re-pushes the empty reading. Deliberately does NOT disarm Measure (§4.5.6).
static func _measure_escape(app) -> void:
	app.bridge.measure_clear()
	_measure_points = PackedVector2Array()
	_section_result = {}
	_apply_style(app)
	app.viewport.tool_overlay.set_handles([])
	if app.section_strip != null:
		app.section_strip.clear()
	_push(app)
	_refresh_bar()
	## Escape clears the chain but leaves Measure armed -- re-measuring is
	## overwhelmingly the likely next action, so this does not fall through
	## to the default tool-manager disarm.

## Rebuilds the options bar if its singleton exists (it may not, e.g. in probes
## that construct no shell), so the 'n of m points' text tracks state.
static func _refresh_bar() -> void:
	var bar := DccToolBar.instance()
	if bar != null:
		bar.refresh()

## One dispatch for six modes. Each one hands the right dock the same
## `(mode, data)` pair, so the dock has one Measure context rather than six --
## see `right_dock.gd`'s own `_build_measure`.
static func _push(app) -> void:
	if not app.right_dock_ctrl.has_method("show_measure"):
		return
	var pts := _measure_points
	var data: Dictionary = {}
	match _measure_mode:
		"area":
			if pts.size() >= 3:
				data = app.bridge.measure_area(pts)
		"radius":
			if pts.size() >= 2:
				data = app.bridge.measure_radius(pts[0].x, pts[0].y, pts[1].x, pts[1].y)
		"vertical":
			if pts.size() >= 2:
				data = app.bridge.measure_vertical(pts[0].x, pts[0].y, pts[1].x, pts[1].y)
		"section":
			if pts.size() >= 2:
				data = app.bridge.measure_section(pts[0].x, pts[0].y, pts[1].x, pts[1].y, _section_samples)
				_section_result = data
				if app.section_strip != null:
					app.section_strip.show_profile(data, _section_channel, _section_exaggeration)
		_:
			## Distance and Bearing read the same chain result; the dock
			## presents it differently (Bearing leads with the heading pair,
			## Distance with the total).
			data = app.bridge.measure_result()
	app.right_dock_ctrl.show_measure(data, _measure_mode)

# -- Region select ------------------------------------------------------------

## Latched on the gesture's first drag sample, cleared on release -- the
## press-drag-release lifecycle `map_dragged`/`map_released` give this file,
## since `map_overlay.gd` deliberately exposes no separate "press" signal of
## its own (`map_clicked` already means something else: a placement click).
static var _region_origin: Vector2 = Vector2(-1, -1)

## Drag sample: latches the origin on the first sample and shows the normalised
## marquee rect (draft, `true`). The engine is not touched until release.
static func _region_drag(app, gx: float, gy: float) -> void:
	if _region_origin.x < 0:
		_region_origin = Vector2(gx, gy)
	var rect := Rect2(_region_origin, Vector2(gx, gy) - _region_origin)
	app.viewport.tool_overlay.set_region(rect.abs(), true)

## Release: commits the marquee to the engine via `region_set` and shows the dock
## readout. `valid` false (released off-map) collapses it to the origin, i.e.
## an empty rect. A rect under 1 cell in either axis is discarded rather than
## committed, and the latch is always reset.
static func _region_release(app, gx: float, gy: float, valid: bool) -> void:
	if _region_origin.x < 0:
		return   ## A release with no matching drag (e.g. a plain click) -- nothing to commit.
	var end := Vector2(gx, gy) if valid else _region_origin
	var rect := Rect2(_region_origin, end - _region_origin).abs()
	_region_origin = Vector2(-1, -1)
	if rect.size.x < 1.0 or rect.size.y < 1.0:
		app.viewport.tool_overlay.set_region(Rect2())
		return
	app.bridge.region_set(rect.position.x, rect.position.y, rect.size.x, rect.size.y)
	app.viewport.tool_overlay.set_region(rect, false)
	if app.right_dock_ctrl.has_method("show_region"):
		app.right_dock_ctrl.show_region(app.bridge.region_get())

## §4.5.6 names only "way, route, measure" as Escape's special-cased tools --
## Region select is not one of them, so Escape here means the plain
## "otherwise disarms back to Inspect" rule, same as any tool with no
## registered handler at all. This handler exists only to clean up Region's
## own state (the marquee, the latched drag origin) *before* performing that
## same default disarm itself -- registering it at all, rather than leaving
## Region with no escape handler, would otherwise skip that cleanup.
static func _region_escape(app) -> void:
	_region_origin = Vector2(-1, -1)
	app.bridge.region_clear()
	app.viewport.tool_overlay.set_region(Rect2())
	var btn: BaseButton = app.tool_group.get_pressed_button()
	if btn != null:
		btn.button_pressed = false
	app.arm_tool("inspect")


# -- 3D-5: what the 3D view will not do, and why --------------------------------

## **The tools and card rows that are 2D-map edits, and the reason 3D gives for each** (`3D_VIEWPORT_SCOPE.md` §3.14's
## "2D features in 3D" table; every unavailable control carries its reason, the `CommandIndex` convention). The first
## three strings are the table's own; the fourth is the same thing for the tools that place something with a click.
## Inspect and Measure work in 3D (a pick feeds them, `ViewportHost`'s `map_clicked`), so they are not listed.
const REASON_3D_BRUSH := "Brushes paint on the 2D map; switch to 2D to edit."
const REASON_3D_SELECT := "Selections are drawn on the 2D map."
const REASON_3D_DRAG := "Drag places on the 2D map."
const REASON_3D_PLACE := "Places are put down on the 2D map; switch to 2D to place."
## Tool id -> reason. `colour_fill` is CARTO's colour paint (Ruling CN); `territory` is painted like a brush.
const TOOLS_LOCKED_IN_3D := {
	"sculpt": REASON_3D_BRUSH, "paint": REASON_3D_BRUSH, "colour_fill": REASON_3D_BRUSH,
	"region": REASON_3D_SELECT, "territory": REASON_3D_SELECT, "territory_lasso": REASON_3D_SELECT,
	"label": REASON_3D_DRAG, "icon": REASON_3D_DRAG, "poi": REASON_3D_DRAG, "move_element": REASON_3D_DRAG,
	"settlement": REASON_3D_PLACE, "way": REASON_3D_PLACE, "route": REASON_3D_PLACE, "conflict": REASON_3D_PLACE,
}

## Why tool `id` cannot be armed while 3D shows, or "" when it can (an unlisted tool is allowed: the list is the
## refusals, so a tool added later is not silently locked).
static func tool_3d_reason(id: String) -> String:
	return String(TOOLS_LOCKED_IN_3D.get(id, ""))

## The card sections whose rows edit the map through a 2D tool, and the ids in other sections that arm one and then
## act on the cell at once (so, with the arm refused, they would edit with no tool armed).
const CARD_SECTIONS_LOCKED_IN_3D := ["place", "draft", "tool"]
const CARD_ROWS_LOCKED_IN_3D := {"carto.region_start": REASON_3D_SELECT, "world.sculpt_here": REASON_3D_BRUSH}

## The reason a context-card row is disabled in 3D, or "" when it stays as it is. Rows that only read (Info here,
## Measure from here, Cross-section from here, a river's Select, notes) are untouched.
static func row_3d_reason(row: Dictionary) -> String:
	var id := String(row.get("id", ""))
	if CARD_ROWS_LOCKED_IN_3D.has(id):
		return String(CARD_ROWS_LOCKED_IN_3D[id])
	if CARD_SECTIONS_LOCKED_IN_3D.has(String(row.get("section", ""))):
		return REASON_3D_PLACE
	return ""
