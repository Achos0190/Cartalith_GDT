extends RefCounted

## FX-08b (Ruling LC items 3, 10, 12, 22, 27): **everything the user reads about a regenerate that keeps their work**: the
## question before a run, the card after one that failed, the rows of the waiting list, and the two cards of "Center
## landmasses".
##
## All static. The cards are built from `DccWidgets.modal_card()`, so they look and behave like the shell's other questions on the
## three forms (Esc and the close box cancel; the phone gets a full sheet). The facts come from the engine
## (`EngineBridge.regenerate_plan()`, `regenerate_unfitted()`); this file only words and lays them out.
##
## Must never: run anything the user did not press, or hide a row it has no words for (an unknown kind is shown by its own
## name). Preloaded, not a `class_name`, so adding it needs no `--import` pass.

## How the user's own things are called, by the engine's kind (`WorldGen::regen_inventory`) or the shell's
## (`DccApp.own_work`): one, then several.
const KINDS := {
	"labels": ["label", "labels"],
	"label_edits": ["change to a map label", "changes to map labels"],
	"icons": ["map icon", "map icons"],
	"pois": ["point of interest", "points of interest"],
	"custom_pins": ["pin", "pins"],
	"ways": ["road or path you drew", "roads and paths you drew"],
	"routes": ["route", "routes"],
	"journeys": ["saved journey", "saved journeys"],
	"region": ["selected area", "selected areas"],
	"painted_cells": ["painted cell", "painted cells"],
	"claimed_cells": ["cell of painted border", "cells of painted border"],
	"colour_marks": ["colour mark", "colour marks"],
	"sculpt_strokes": ["sculpting stroke", "sculpting strokes"],
	"sculpt_draft": ["sculpting stroke not committed yet", "sculpting strokes not committed yet"],
	"forced_lake_cells": ["cell of lakes you made", "cells of lakes you made"],
	"frozen_towns": ["town with a saved layout", "towns with a saved layout"],
	"vault_links": ["linked note", "linked notes"],
	"map_snapshots": ["map picture in a note", "map pictures in notes"],
	"timeline_decisions": ["timeline choice", "timeline choices"],
	"timeline_events": ["imported event", "imported events"],
	"timeline_range": ["start or end of the timeline", "start and end of the timeline"],
	"conflicts": ["conflict", "conflicts"],
	"landmark_names": ["landmark you changed", "landmarks you changed"],
	"place_edits": ["settlement you changed", "settlements you changed"],
	"faction_edits": ["change to a faction", "changes to factions"],
	"religions": ["religion you made", "religions you made"],
	"recorded_years": ["recorded year", "recorded years"],
	"removals": ["thing you removed", "things you removed"],
	"paint_draft": ["painted stroke not committed yet", "painted strokes not committed yet"],
	"border_draft": ["border stroke not committed yet", "border strokes not committed yet"],
	"way_draft": ["road or path you began", "roads and paths you began"],
	"route_draft": ["route you began", "routes you began"],
	"label_styles": ["label style you set", "label styles you set"],
	"label_locks": ["label place you locked", "label places you locked"],
	"measurements": ["saved measurement", "saved measurements"],
	"bookmarks": ["bookmark", "bookmarks"],
	"conflict_draft": ["conflict you began", "conflicts you began"],
	"stops_draft": ["journey stop you picked", "journey stops you picked"],
}

## What a row of the report is about when it has no name of its own, by the engine's kind (`regen_keep::Flag::kind`).
const NAMELESS := {
	"years": "Recorded years", "link": "Linked note", "snapshot": "Map picture", "conflict": "Conflict", "town": "Town layout",
	"poi": "Point of interest", "icon": "Map icon", "journey": "Journey", "label": "Map label", "landmark_name": "Landmark",
	"belief": "Faith simulation", "region": "Selected area", "colour_marks": "Colour marks", "place": "Settlement",
	"timeline_decision": "Timeline choice", "event": "Imported event", "province": "Province", "continent": "Landmass",
	"terrain": "Change to the ground",
}

## Report rows the question before the run already named, so the list after it does not repeat them.
const TOLD_BEFORE := ["terrain", "removals", "borders"]

## The boxes of "which newer rules" (owner, 2026-12-24), by the engine's id (`rules_question.rs`, `BOXES`): the name, then
## what a tick changes on the map. An id without words here is shown by its id.
const RULES := {
	"borders": ["Borders follow the land", "Borders of nations and provinces run along rivers and mountain ridges, not in straight lines."],
	"towns": ["Towns at their river and shore", "Towns stand on the river bank or at their harbour, and their streets and walls are laid out again. A town with a saved layout keeps it."],
	"roads": ["Shared roads and sea lanes", "Roads join into main roads and cross the rivers you see. Ships use sea lanes and river ports."],
	"states": ["City-states and hamlets", "Small city-states appear, and hamlets where roads meet. Garrisons and armies are counted anew, and towns get a founding year."],
	"rivers": ["Rivers and lakes", "Rivers wander over flat land and reach the sea. Lakes fill as far as their water allows."],
	"land": ["Mountains, rock, volcanoes and ice", "Mountain heights, ice, volcanoes, coasts and limestone country follow the newer rules."],
	"journeys": ["Journeys on rivers", "Journey times count the current and the size of the boat."],
	"names": ["Names and landmarks", "Rivers, mountains and cliffs get names, and temples, tombs and monuments appear."],
}

## What a project whose land is older than today's land rules is told before a Generate, at the top of the card that asks
## anyway or of one of its own (Ruling LC item 78; which projects: `regenerate_plan`'s `older_land`, `rules_question.rs`).
## It holds whatever the boxes say: they no longer decide whether the land changes.
const LAND_WARNING := "Generate makes new land by today's rules, so the land will change. Cancel keeps the open map as it is."
## Where a map came from that no Generate gives again (`regenerate_plan`'s `replaces`; owner, Ruling LC item 81), and what
## follows on both. The gap takes `TODAYS_RULES` when the map is an older project's too: one warning says both.
const REPLACED := {
	"region": "This map was cut out of another one.",
	"import": "This map was made from an imported picture.",
}
const REPLACE_WARNING := "%s Generate replaces it with a different map%s. Cancel keeps the open map as it is."
const TODAYS_RULES := ", made by today's rules"
## What new rules can do to the user's own things, under the boxes.
const MOVES := "Towns and roads can move; what no longer fits goes to the waiting list."
## The advice on a card whose run loses something.
const SAVE_FIRST := "Save the project first if you want to keep a copy."
## How far a box's sentence stands in, px: under the name, past the tick box. A judgement.
const RULE_INDENT := 24
## Card width on desktop and tablet, px (a phone's sheet has its own: `_card`). A judgement: a sentence with a thing's name and why reads without cramping.
const LIST_W := 460
## The most of a list shown at once there, px; more scrolls. A judgement: the card stays clear of a 800 px high tablet.
const LIST_MAX_H := 380.0
## The least of a list shown, and what stays free round its card, px. Judgements: one box with its sentence; the card's shadow.
const LIST_MIN_H := 60.0
const LIST_CLEAR := 16.0
## The longest list drawn whole. A judgement: more than the turn's three lines, less than a small phone's sheet.
const LINES_MAX := 8

## `text` as a sentence: a capital first, one full stop last.
static func sentence(text: String) -> String:
	var t := text.strip_edges()
	return t if t == "" else t[0].to_upper() + t.substr(1) + ("" if t.ends_with(".") else ".")

## `[{kind, count}]` as lines, "3 labels".
static func counted(rows: Array) -> PackedStringArray:
	var out := PackedStringArray()
	for r in rows:
		var n := int(r["count"])
		var words: Array = KINDS.get(String(r["kind"]), [])
		var one := String(r["kind"]).replace("_", " ")
		out.append("%d %s" % [n, one if words.is_empty() else String(words[0 if n == 1 else 1])])
	return out

## The changes a regenerate cannot make again (`regenerate_plan`'s `lost`) as lines: "Erode (droplet), 2 times"; a row
## without a count is its own sentence (an older project, which cannot say how much there is).
static func lost_lines(rows: Array) -> PackedStringArray:
	var out := PackedStringArray()
	for r in rows:
		var n := int(r.get("count", 0))
		if n > 0:
			out.append("%s, %s" % [r["name"], "once" if n == 1 else "%d times" % n])
		else:
			out.append(sentence(String(r["reason"])))
	return out

## Whether a regenerate as `plan` says has something to ask first: something lost, or another map (`warning`).
static func must_ask(plan: Dictionary) -> bool:
	return warning(plan) != "" or _loses(plan)

## What the card must say first when the run as `plan` says gives another map: the open one is a cut-out region or an imported
## picture (`replaces`), its land is older than today's rules (`older_land`), or both. "" when it gives this map again.
static func warning(plan: Dictionary) -> String:
	var older := bool(plan.get("older_land", false))
	if plan.has("replaces"):
		return REPLACE_WARNING % [REPLACED[plan["replaces"]], TODAYS_RULES if older else ""]
	return LAND_WARNING if older else ""

## Whether a regenerate as `plan` says loses something of the user's.
static func _loses(plan: Dictionary) -> bool:
	if plan.is_empty():
		return true
	if not (plan["lost"] as Array).is_empty():
		return true
	return not bool(plan["ok"]) and (bool(plan.get("held", false)) or not (plan["kept"] as Array).is_empty())

## The question before a regenerate; `go` runs only on its answer, with the ids of the boxes left unticked
## (`PackedStringArray`), or `null` when no rule was asked about. `plan` is `EngineBridge.regenerate_plan()`, `{}` with an engine too old to keep anything. `rules`
## is `EngineBridge.rules_question()`: the newer rules this project does not have yet, asked in the same card, so there is
## never a second question. A plan with a `warning` puts it on the card, and makes one where nothing else
## asks; with `older_land`, `go` then gets the ids although there are no boxes (`DccApp.take_rules` notes the confirmed Generate). Returns the dialog.
static func ask(app: Node, plan: Dictionary, rules: Array, go: Callable) -> AcceptDialog:
	var boxes := {}
	var older := bool(plan.get("older_land", false))
	var warn := warning(plan)
	var replaces := plan.has("replaces")
	var run := func() -> void:
		if rules.is_empty() and not older:
			go.call(null)
			return
		var left := PackedStringArray()
		for id in boxes:
			if not (boxes[id] as CheckBox).button_pressed:
				left.append(id)
		go.call(left)
	if not _loses(plan):
		var only := _card(app, "Replace this map?" if replaces else "New land for this world" if rules.is_empty() else "New rules for this world", DccWidgets.MODAL_CONFIRM)
		var col: VBoxContainer = only["body"]
		if warn != "":
			_warn(col, warn)
		if not rules.is_empty():
			_rules(app, _scroller(only), rules, boxes)
		_advice(only["body"], SAVE_FIRST if replaces else "Your own work is kept. " + MOVES)
		DccWidgets.modal_choices(only, {"cancel": "Cancel", "safe": {"text": "Generate", "on": run}})
		return _show(only, app)
	var card := _card(app, "Replace this map?" if replaces else "Regenerate this world?", DccWidgets.MODAL_DESTRUCTIVE)
	var outer: VBoxContainer = card["body"]
	if warn != "":
		_warn(outer, warn)   ## above the list, so that it cannot be scrolled away
	var body: VBoxContainer = outer if rules.is_empty() else _scroller(card)
	card["body"] = body
	var answer := "Regenerate"
	if plan.is_empty():
		DccWidgets.modal_prose(body, "This version of the app cannot keep your work: everything you placed, drew, painted or changed is lost.")
		answer = "Generate without my work"
	elif bool(plan["ok"]):
		DccWidgets.modal_prose(body, "Your own work is kept and put back. This cannot be made again:")
		_lines(card, lost_lines(plan["lost"]))
	else:
		answer = "Generate without my work"
		var why := "" if replaces else sentence(String(plan.get("reason", ""))) + " "   ## the warning said it
		if bool(plan.get("held", false)):
			DccWidgets.modal_prose(body, why + "Your work from the last try is still waiting to be put back, and is lost if you go on.")
		else:
			DccWidgets.modal_prose(body, why + "This is lost if you go on:")
			_lines(card, counted(plan["kept"]) + lost_lines(plan["lost"]))
	if not rules.is_empty():
		_rules(app, body, rules, boxes)
	card["body"] = outer
	if not bool(plan.get("held", false)):
		_advice(outer, (MOVES + " " if not rules.is_empty() and bool(plan.get("ok", false)) else "") + SAVE_FIRST)
	DccWidgets.modal_choices(card, {"cancel": "Cancel", "destructive": {"text": answer, "on": run}})
	return _show(card, app)

## `warning`'s text as the card's own; the node name is what the drive finds it by.
static func _warn(col: VBoxContainer, text: String) -> void:
	DccWidgets.modal_prose(col, text).name = "LandWarning"

## The tick boxes: why they are asked, "All" and "None", then one box a rule group with its sentence. Fills `boxes` with
## `{id: CheckBox}`. Must never change a rule itself: the answer does (`DccApp.take_rules`).
static func _rules(app: Node, col: VBoxContainer, rules: Array, boxes: Dictionary) -> void:
	DccWidgets.modal_prose(col, "This project was made with older rules. Tick the new ones it should take. A rule you leave unticked stays as it was, and you are asked again next time. " + sentence(app.undo_where() + " puts the old rules back"))
	var both := HBoxContainer.new()
	both.add_theme_constant_override("separation", 8)
	col.add_child(both)
	for all in [true, false]:
		var b := DccWidgets.modal_quiet(both, "All" if all else "None", func() -> void:
			for id in boxes:
				(boxes[id] as CheckBox).button_pressed = all)
		b.name = "RulesAll" if all else "RulesNone"
	for r in rules:
		var id := String(r["id"])
		var words: Array = RULES.get(id, [id, ""])
		var row := VBoxContainer.new()
		row.add_theme_constant_override("separation", 0)
		col.add_child(row)
		var cb := DccWidgets.tick_box(row, words[0], bool(r["ticked"]))
		cb.name = "Rule_" + id
		cb.tooltip_text = words[1]
		cb.mouse_filter = Control.MOUSE_FILTER_PASS   # a swipe that begins on a box still scrolls the list
		cb.add_theme_font_size_override("font_size", DccTheme.FS_BODY)
		var under := VBoxContainer.new()
		DccWidgets.pad(row, RULE_INDENT, 0, 0, 0).add_child(under)
		_advice(under, words[1])
		## The engine cannot tell an old value from the user's own choice (`rules_question.rs`): say what that did to the box.
		var unsure: PackedStringArray = r.get("unsure", PackedStringArray())
		if not unsure.is_empty():
			var names := PackedStringArray()
			for k in unsure:
				names.append(app.bridge.rule_label(k))
			_advice(under, "Not ticked: the old rule may be your own choice." if unsure == (r["keys"] as PackedStringArray) else
				"Not included, it may be your own choice: %s." % ", ".join(names))
			under.get_child(-1).name = "Unsure"
		boxes[id] = cb

## After a run that failed: the work is safe but only in memory. `again` is the same run once more.
static func failed(app: Node, again: Callable) -> AcceptDialog:
	var card := _card(app, "The world could not be made", DccWidgets.MODAL_CONFIRM)
	DccWidgets.modal_prose(card["body"], "Something went wrong, so the map is empty. Your work is safe, but only while Cartalith stays open. Generate again to get everything back.")
	_advice(card["body"], "Later: press Generate world. Do not change the seed or the size first.")
	DccWidgets.modal_choices(card, {"cancel": "Not now", "safe": {"text": "Generate again", "on": again}})
	return _show(card, app)

## Before closing the app or opening or making another world while work waits after a failed run. `question` and `go_text`
## are the caller's; `go` runs only on that answer.
static func waiting_work(app: Node, title: String, question: String, go_text: String, go: Callable, again: Callable) -> AcceptDialog:
	var card := _card(app, title, DccWidgets.MODAL_CONFIRM)
	DccWidgets.modal_prose(card["body"], "Your work on the last world is waiting to be put back and cannot be saved yet. It is lost if you go on. " + question)
	_advice(card["body"], "Generate again brings it back; then you can save it.")
	DccWidgets.modal_choices(card, {"cancel": "Cancel", "destructive": {"text": go_text, "on": go}, "safe": {"text": "Generate again", "on": again}})
	return _show(card, app)

## The question before "Center landmasses". `baked`: how many baked map tiles no longer fit the turned land.
static func ask_center(app: Node, baked: int, go: Callable) -> AcceptDialog:
	var card := _card(app, "Center landmasses", DccWidgets.MODAL_DESTRUCTIVE)
	DccWidgets.modal_prose(card["body"], "Turns the map so that its edge runs through open sea. Everything you placed, drew or painted moves with the land.")
	var lines := PackedStringArray([
		"Settlements, roads and borders leave the map. They come back as you left them when you regenerate the world.",
		"What you did before can no longer be undone.",
	])
	if baked > 0:
		lines.append("%d baked map tile%s no longer used." % [baked, " is" if baked == 1 else "s are"])
	_lines(card, lines)
	DccWidgets.modal_choices(card, {"cancel": "Cancel", "destructive": {"text": "Center the map", "on": go}})
	return _show(card, app)

## After it: what could not move whole (`rows`, `center_landmasses`' `not_turned`), and the offer to regenerate now.
static func centered(app: Node, rows: Array, regenerate: Callable) -> AcceptDialog:
	var card := _card(app, "The map is centered", DccWidgets.MODAL_CONFIRM)
	DccWidgets.modal_prose(card["body"], "Your settlements, roads and borders come back when you regenerate the world.")
	if not rows.is_empty():
		DccWidgets.modal_prose(card["body"], "This could not move along whole:")
		var lines := PackedStringArray()
		for r in rows:
			lines.append("%s: %s" % [_name(r), String(r["reason"])])
		_lines(card, lines)
	DccWidgets.modal_choices(card, {"cancel": "Later", "safe": {"text": "Regenerate now", "on": regenerate}})
	return _show(card, app)

## Writes the waiting list into `col` (FX-08c: a column of the right dock, `RightDock.open_waiting_list`, no longer a card):
## settlements that have no place in this world, each with "Put it on the map"; journeys that were laid again; whatever else
## is kept without fitting. An invalid `show` (no map on the screen) makes no row pressable. `refused` holds the reasons of presses that did not work, by settlement id. `put(id)` and
## `show(row)` are the dock's: a row with a place to show (`place_of`) is one press target that calls `show`, and the one
## whose `key` is `chosen` is outlined. `k` is the shell's phone scale, 1 elsewhere. Must never change the selection.
static func fill_waiting(col: VBoxContainer, bridge: EngineBridge, refused: Dictionary, chosen: String, put: Callable, show: Callable, k: float) -> void:
	for c in col.get_children():
		col.remove_child(c)
		c.queue_free()
	var rows := shown_rows(bridge.regenerate_unfitted())
	var places := rows.filter(func(r): return r["kind"] == "place")
	var journeys := rows.filter(func(r): return r["kind"] == "journey")
	var rest := rows.filter(func(r): return r["kind"] != "place" and r["kind"] != "journey")
	if rows.is_empty():
		DccWidgets.modal_prose(col, "Nothing is waiting: everything you made is on the map.")
		return
	var item := func(r: Dictionary, node_name: String) -> VBoxContainer:
		var on_show := show.bind(r) if show.is_valid() and place_of(bridge, r) != Vector2.INF else Callable()
		return _item(col, r, node_name, on_show, key(r) == chosen, k)
	if not places.is_empty():
		DccWidgets.modal_prose(col, "These settlements are kept, but this world has no place for them.")
	for r in places:
		var id := int(r["id"])
		var row: VBoxContainer = item.call(r, "WaitingPlace")
		if refused.has(id):
			var no := DccTheme.label(sentence("Not possible: " + String(refused[id])), "block", DccTheme.FS_BODY)
			no.name = "Refused"
			no.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
			row.add_child(no)
		var b := DccWidgets.modal_quiet(row, "Put it on the map", put.bind(id))
		b.name = "PutOnMap"
		b.size_flags_horizontal = Control.SIZE_FILL if DccTheme.is_phone() else Control.SIZE_SHRINK_BEGIN
	if not journeys.is_empty():
		DccWidgets.modal_prose(col, "These journeys were checked against the new ground.")
	for r in journeys:
		item.call(r, "WaitingJourney")
	if not rest.is_empty():
		DccWidgets.modal_prose(col, "This is kept too, but no longer fits this world.")
	for r in rest:
		item.call(r, "WaitingOther")

## What names a row between two readings of the list: its kind and its own id.
static func key(r: Dictionary) -> String:
	return "%s %s" % [r["kind"], r.get("id", "")]

## What makes a row new to the user: all it says, but not where on the map, since that turns with "Center landmasses".
static func seen_key(r: Dictionary) -> String:
	var said := r.duplicate()
	said.erase("x")
	said.erase("y")
	return str(said)

## The point on the map (in cells; a settlement's is the middle of its cell) where the row's thing is, or stood;
## `Vector2.INF` when there is no such place: a note, a journey, recorded years, a mark that was deleted, or a waiting
## settlement from an engine too old to say. Marks move: ask with a row just read (the list reads again at every edit).
static func place_of(bridge: EngineBridge, r: Dictionary) -> Vector2:
	var id := String(r.get("id", ""))
	match String(r["kind"]):
		"place":
			return _at(r) + Vector2(0.5, 0.5)
		"town":   # a drawn town whose settlement moved; one whose settlement waits has its own row
			for s in bridge.settlements():
				if str(s["tid"]) == id:
					return _at(s) + Vector2(0.5, 0.5)
		"poi":
			for q in bridge.poi_list():
				if str(q["id"]) == id:
					return _at(q)
		"icon":
			return _at(r)   # `EngineBridge.regenerate_unfitted` finds it: its id is no name
		"conflict":
			for c in bridge.conflict_list():
				if str(c["id"]) == id and not (c["points"] as PackedVector2Array).is_empty():
					return c["points"][0]
	return Vector2.INF

## The cell a dictionary names, or `Vector2.INF` when it names none (never the map's corner).
static func _at(d: Dictionary) -> Vector2:
	return Vector2(float(d["x"]), float(d["y"])) if d.has("x") and d.has("y") else Vector2.INF

## The report's rows the list shows: all but what the question before the run named already.
static func shown_rows(rows: Array) -> Array:
	return rows.filter(func(r): return bool(r["stored"]) or not TOLD_BEFORE.has(String(r["kind"])))

## One line for the status bar and the phone's toast, or "" when nothing waits.
static func summary(rows: Array) -> String:
	var n := {"place": 0, "journey": 0, "": 0}
	for r in shown_rows(rows):
		n[r["kind"] if n.has(r["kind"]) else ""] += 1
	var parts := PackedStringArray()
	if n["place"] > 0:
		parts.append("%d settlement%s" % [n["place"], " waits" if n["place"] == 1 else "s wait"])
	if n["journey"] > 0:
		parts.append("%d journey%s to check" % [n["journey"], "" if n["journey"] == 1 else "s"])
	if n[""] > 0:
		parts.append("%d other thing%s no longer fit%s" % [n[""], "" if n[""] == 1 else "s", "s" if n[""] == 1 else ""])
	return "" if parts.is_empty() else ", ".join(parts) + ": see the Waiting list under WORLD ▸ Generate"

## A dock button that opens the list and says how much is in it; hidden while nothing waits. Keeps itself up to date.
static func button(parent: Control, app: Node, bridge: EngineBridge) -> Button:
	var b := DccWidgets.action(parent, "Waiting list…", func(): app.open_waiting_list())
	b.name = "WaitingListButton"
	b.set_meta(DccWidgets.UNCOUNTED_META, true)
	b.tooltip_text = "Settlements and other work of yours that have no place in this world. Put a settlement back on the map from here."
	var watch := Watch.new()
	watch.count = func() -> int: return 0 if bridge.generating else shown_rows(bridge.regenerate_unfitted()).size()
	b.add_child(watch)
	bridge.waiting_changed.connect(watch.refresh)
	watch.refresh()
	return b

## Keeps the button above up to date. A node of its own, because a method's connection ends with its object and with
## nothing else: the phone moves the dock's rows between sheets, so leaving the tree is not the end of a button.
class Watch extends Node:
	## How many rows the list shows now.
	var count: Callable

	func refresh() -> void:
		var b: Button = get_parent()
		var n: int = count.call()
		b.visible = n > 0
		b.text = "Waiting list (%d)…" % n

## A row's name, or what it is when it has none.
static func _name(r: Dictionary) -> String:
	var n := String(r.get("name", ""))
	var kind := String(r["kind"])
	return n if n != "" else String(NAMELESS.get(kind, kind.replace("_", " ").capitalize()))

## One entry: its name, then why. Returns the entry, for a button under it. With a valid `on_show` the whole entry is one
## button (its name in the accent, as every name in this dock that leads somewhere); `chosen` outlines it.
static func _item(col: VBoxContainer, r: Dictionary, node_name: String, on_show: Callable, chosen: bool, k: float) -> VBoxContainer:
	var box := DccWidgets.modal_inset(col)
	var panel := box.get_parent() as PanelContainer
	panel.name = node_name
	var sb := panel.get_theme_stylebox("panel") as StyleBoxFlat
	for side in [SIDE_LEFT, SIDE_TOP, SIDE_RIGHT, SIDE_BOTTOM]:
		sb.set_content_margin(side, sb.get_content_margin(side) * k)
	if chosen:
		sb.border_color = DccTheme.c("accent")
		sb.set_border_width_all(maxi(1, roundi(k)))
	box.add_theme_constant_override("separation", roundi(6 * k))
	if on_show.is_valid():
		var hit := DccWidgets.text_button(panel, "", on_show)
		hit.name = "ShowPlace"
		hit.tooltip_text = "Show the place on the map."
		hit.accessibility_name = "Show %s on the map" % _name(r)
		hit.mouse_filter = Control.MOUSE_FILTER_PASS   # a swipe that begins on a row still scrolls the list
		panel.move_child(hit, 0)
		box.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var title := DccTheme.label(_name(r), "accent" if on_show.is_valid() else "text_bright", DccTheme.FS_BODY)
	title.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	box.add_child(title)
	var why := DccTheme.label(sentence(String(r["reason"])), "text_secondary", DccTheme.FS_BODY)
	why.name = "Reason"
	why.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	box.add_child(why)
	return box

## What to do about it, under the prose. Not `DccWidgets.modal_foot`: its ink is about 2.6 : 1 on the light card, and this
## is the one line that keeps the user's work (4.5 : 1 is the least for text, WCAG 2.1 AA).
static func _advice(parent: Control, text: String) -> void:
	var l := DccTheme.label(text, "text_dim", DccTheme.FS_BODY)
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	parent.add_child(l)

## A list of plain lines; one of more than `LINES_MAX` scrolls, so that the answers stay on the screen.
static func _lines(card: Dictionary, lines: PackedStringArray) -> void:
	var list := DccWidgets.modal_list(card["body"] if lines.size() <= LINES_MAX or card.has("scroll") else _scroller(card))
	for l in lines:
		DccWidgets.modal_list_row(list, "accent", l)

## Makes the card's body a head-high column that scrolls: the rest of the sheet on a phone, up to `LIST_MAX_H` elsewhere.
static func _scroller(card: Dictionary) -> VBoxContainer:
	var body: VBoxContainer = card["body"]
	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	body.add_child(scroll)
	var col := VBoxContainer.new()
	col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	col.add_theme_constant_override("separation", 11)
	scroll.add_child(col)
	if DccTheme.is_phone():
		(body.get_parent() as Control).size_flags_vertical = Control.SIZE_EXPAND_FILL
		scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	card["scroll"] = scroll   # `_show` gives it its height
	return col

## Gives a scrolling card on desktop or tablet its height: as high as its rows, at most `LIST_MAX_H`, and less in a window too
## low for that, so that the answers stay on the screen. The rows' height is known only once their texts have wrapped, so it is
## taken again for a few frames, and at every change of the window's size (a list cut its last sentence, and in a window under
## 546 px the answers were out of reach, 2026-12-24).
static func _fit_list(card: Dictionary, app: Node) -> void:
	for i in 4:
		await app.get_tree().process_frame
		if not is_instance_valid(card["dialog"]) or not card["dialog"].visible:
			return
		var dlg: AcceptDialog = card["dialog"]
		var scroll: ScrollContainer = card["scroll"]
		var rows: float = (scroll.get_child(0) as Control).get_combined_minimum_size().y + scroll.get_theme_stylebox("panel").get_minimum_size().y
		var around: float = (card["root"] as Control).get_combined_minimum_size().y - scroll.custom_minimum_size.y
		var room := maxf(LIST_MIN_H, app.get_viewport().get_visible_rect().size.y - around - LIST_CLEAR)
		scroll.custom_minimum_size.y = ceilf(minf(minf(rows, LIST_MAX_H), room))
		dlg.reset_size()
		PopoutHost.reshape(dlg, dlg.size)

## A `DccWidgets.modal_card` wide enough for these texts, or the sheet's own width on a phone.
static func _card(app: Node, title: String, variant: int) -> Dictionary:
	return DccWidgets.modal_card(app, title, variant, DccWidgets.MODAL_W if DccTheme.is_phone() else LIST_W)

## Opens the card and returns its dialog. **On the phone the sheet's content is cut to the sheet once it is laid out:**
## `AcceptDialog` sizes it once, while it opens, at a height taken before the phone's scale, and a list that fills the
## sheet then pushed the answers 39 px under its lower edge (measured 2026-12-24, 450 x 975). There they also lie under the
## dialog's own empty button bar, which took every tap meant for them, so the bar goes.
static func _show(card: Dictionary, app: Node) -> AcceptDialog:
	DccWidgets.modal_present(card, app)
	var dlg: AcceptDialog = card["dialog"]
	if DccTheme.is_phone():
		(dlg.get_ok_button().get_parent() as Control).hide()
		var fit := func() -> void:
			if is_instance_valid(dlg) and dlg.visible:
				var root: Control = card["root"]
				root.size.y = minf(root.size.y, dlg.get_visible_rect().size.y - 2.0 * root.position.y)
		dlg.get_tree().process_frame.connect(func() -> void: fit.call_deferred(), CONNECT_ONE_SHOT)
	elif card.has("scroll"):
		var fit := _fit_list.bind(card, app)
		var view := app.get_viewport()
		view.size_changed.connect(fit)
		dlg.tree_exiting.connect(func() -> void: view.size_changed.disconnect(fit))
		fit.call()
	return dlg
