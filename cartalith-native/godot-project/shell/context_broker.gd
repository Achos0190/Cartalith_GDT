extends RefCounted
## `MAP_CONTEXT_SCOPE.md` §3 and §9.1: **one request, many providers, one
## presenter** -- CM-1's broker. Owned by `app.gd`, like its other brokers.
##
## `map_overlay.gd` reports a context gesture as `context_requested(req)`: the
## point, every pick under it (`hits`), and which pointer made it. This file
## adds what only the shell knows, asks every provider for rows, merges them
## into §4.1's section order and presents them.
##
## ## The request (`build_request`)
##
## The overlay's `{gx, gy, screen_pos, hits, source}` plus:
##
##   `domain`      `app.active_domain()`
##   `armed_tool`  `app.armed_tool`
##   `form`        `"phone"` / `"tablet"` / `"desktop"` -- `DccTheme.is_phone()`
##                 and `is_tablet()`, never re-derived (§9.3)
##
## §3's `selection`, `draft` and `finalized` are **absent, not defaulted**: no
## CM-1 provider reads them, and a `draft: {count: 0}` written before anything
## computes it would read as "there is no draft" when the truth is "nobody
## asked". They arrive with the rows that need them (CM-2's Draft section).
##
## ## The provider contract (`context_actions`)
##
## `GlobalTools.context_actions(app, req)` (static -- that class has no
## instance) and `context_actions(req)` on every entry of `app._workspaces`
## that has one. Each returns an `Array` of Action dictionaries, §3's shape:
##
##   `id`        String, stable -- `"civ.edit"`, not a menu position
##   `label`     String, what the row says
##   `section`   one of `SECTIONS` below (§4.1's order)
##   `enabled`   bool
##   `reason`    String, **required when `enabled` is false** (§4.2)
##   `callable`  Callable, run when the row is chosen
##   `danger`    bool, optional -- Delete-class; carried for CM-2's card
##   `header`    String, optional -- the hit this row acts on, by name; the
##               first one found titles the phone sheet (else `"Here"`)
##
## A provider returns rows for its own domain's verbs and nothing else, and
## returns `[]` rather than a placeholder when it has none. An empty merge
## opens nothing, which is what a right-click in WORLD has always done.
##
## ## The merge
##
## Providers are asked in a fixed order (GlobalTools, then `app._workspaces`
## in registration order), their rows concatenated, then **stably** sorted by
## section. Within a section, a provider's own order is kept -- which is what
## keeps CX-01's Edit · Move viewer to · Delete in that order. A separator
## falls between two rows whose sections differ, which reproduces CX-01's two
## separators exactly.
##
## ## The presenter (CM-2)
##
## **Desktop and tablet: `context_card.gd`** -- §4.1's sectioned card with
## its header readout, Select ▸, disabled-with-reason rows, inline Tool rows,
## keyboard navigation and a filter. Rows may carry, beyond the above:
##
##   `children`  Array of Action rows -- a one-level submenu in the card
##   `param`     `{"value": Callable -> String, "step": Callable(dir)}` -- an
##               inline parameter row (§4.1's Tool section)
##   `shortcut`  String, drawn right-aligned
##
## **Phone, since CM-5** (`MAP_CONTEXT_SCOPE.md` §8.1): a peek/half sheet
## (`app.phone_present_peek_card()` -> `PhoneMenu.peek_card()`), not the
## `PopupMenu` CM-1 shipped -- see this file's own 2026-09-25 history for why
## that PopupMenu is still built as a fallback below (a harness with no phone
## chrome at all). Rows carrying `children` or `param` are still left out
## (peek_card()'s rows are plain buttons, exactly what `PopupMenu` could draw,
## same reason as before: the providers keep their CM-2-only rows off the
## phone via `card_form()`). **Not built here:** §8.1.4's multi-hit "Select ▸"
## chip -- `reselect` is passed through to `peek_card()` but nothing there
## calls it yet.
##
## **Select ▸** (desktop/tablet card only, for now). Picking one object
## re-resolves the request with `hits`
## narrowed to that one object and `all_hits` keeping the full list, so every
## provider's rows are about the picked object and the card can still list the
## rest. Nothing above this section had to change for it: a provider reads
## `hits` as it always did.

## §4.1's sections after the header, in their fixed order.
const SECTIONS: Array = ["draft", "tool", "object", "note", "place", "go", "info"]
## The desktop/tablet presenter's script, preloaded so `card` can be typed.
## Must stay a preload: `context_card.gd` declares no `class_name` (project rule).
const ContextCard := preload("res://shell/context_card.gd")
## CM-3's ring script, preloaded for the same reason as `ContextCard`.
const RadialRing := preload("res://shell/radial_ring.gd")
## CL-3: the Note tab's logic, reused (never copied) for the card's Note section; see `note_rows()`.
const ContextNoteScript := preload("res://shell/context_note.gd")

## The owning `app.gd` (untyped: it is a Control script with no `class_name`).
## Set once by `_init`; every provider, bridge and viewport read goes through it.
## Never null after construction.
var app
## The phone presenter's popup, rebuilt per request (its rows depend on what
## was hit and what it is called, so a cached list would be stale). Null until
## a phone first needs it.
var popup: PopupMenu
## The desktop and tablet presenter. Null until first needed.
var card: ContextCard
## CM-3's ring, desktop only. Null until the first RMB-drag, RMB-hold or Q
## press -- see the "The ring (CM-3)" section below for its whole driver.
var ring: RadialRing
## The last ring-opening gesture's position in `map_overlay.gd`'s local space.
## Kept so `_on_ring_hold_fired` can build the pick-driven request at the
## same point the press happened, not wherever the pointer has drifted to.
var _ring_press_local: Vector2 = Vector2.ZERO
## What the last `resolve()` asked and got -- read by `_on_id`, and by probes.
var last_request: Dictionary = {}
## The merged, section-sorted rows `last_request` produced, exactly as shown --
## `_on_id` indexes this by the popup's item id, so `_present_phone` keeps it equal
## to what is displayed. Reassigned by every `resolve()` and Select ▸ re-resolve.
var last_actions: Array = []


## Stores the owning `app`. Does no work: presenters are built lazily on first
## use (`present`, `_ensure_ring`) so a shell that never right-clicks pays nothing.
func _init(p_app) -> void:
	app = p_app


## `map_overlay.gd`'s `_context_pick`: the read-only label and icon picks, as
## `{kind, id, label?, x, y}` rows. Labels first, then icons, each topmost first
## (the overlay's drawn-box `hand_label_indices_at`, Ruling IF; the engine's
## `icon_pick_all`); `hits_at()` sorts the
## lot by distance.
func engine_picks(gx: float, gy: float, px_per_cell: float, zoom: float = 1.0) -> Array:
	var out: Array = []
	var bridge = app.bridge
	if bridge == null or not bridge.has_world:
		return out
	var labels: Array = []
	## Ruling IF part 2: the boxes the map draws the names in (`MapOverlay.hand_label_indices_at`), not the engine's
	## `label_pick_all` square, which on a 2048-class world missed a click on a hand-placed name's text.
	var li: PackedInt64Array = app.viewport.overlay.hand_label_indices_at(gx, gy)
	if not li.is_empty():
		labels = bridge.label_list()
	for i in li:
		if i < labels.size():
			var lb: Dictionary = labels[i]
			out.append({"kind": "label", "id": int(i), "label": lb.get("text"),
				"x": float(lb.get("x", gx)), "y": float(lb.get("y", gy))})
	for i in bridge.icon_pick_all(gx, gy):
		var ic: Dictionary = bridge.icon_get(int(i))
		if ic.is_empty():
			continue
		out.append({"kind": "icon", "id": int(i), "label": ic.get("slot"),
			"x": float(ic.get("x", gx)), "y": float(ic.get("y", gy))})
	## CM-7's two engine picks (Ruling BA). Each is asked only in the domain
	## whose card carries its verbs -- ways in CIVIL, rivers in WORLD, the
	## domains `MAP_CONTEXT_SCOPE.md` §4.3 puts their rows in -- because a hit
	## with no row of its own on this card would only take the header and a
	## Select ▸ slot from the things that do have rows. `x`/`y` are the nearest
	## point on the way / the picked cell's centre, so `hits_at()`'s distance
	## sort measures to the line, not to an arbitrary anchor.
	var line_px := PICK_LINE_TOUCH_PX if (app.viewport != null and app.viewport.overlay != null and app.viewport.overlay.pick_touch) else PICK_LINE_PX
	var tol := line_px / px_per_cell if px_per_cell > 0.0 else PICK_LINE_FALLBACK_CELLS
	var domain := String(app.active_domain()) if app.has_method("active_domain") else ""
	if domain == "civilization":
		## The nearest way the map draws (FX-16c): a card must not offer Delete for one the user cannot see.
		for w: Dictionary in bridge.way_pick_all(gx, gy, tol):
			if not app.viewport.overlay.way_drawn(w):
				continue
			var store := String(w.get("store", ""))
			var widx := int(w.get("index", -1))
			var title := CivilizationWorkspaceScript.way_title(w)
			out.append({"kind": "way", "id": WAY_ID_BASE.get(store, 0) + widx, "label": title,
				"store": store, "index": widx,
				"x": float(w.get("x", gx)), "y": float(w.get("y", gy))})
			break
	elif domain == "world":
		var r: Dictionary = bridge.river_pick(gx, gy, tol)
		if not r.is_empty():
			out.append({"kind": "river", "id": int(r["cell"]), "label": river_title(r),
				"x": float(r.get("x", gx)), "y": float(r.get("y", gy))})
	return out


## The pick tolerance for a line (a way, a river), in this control's local
## pixels -- `civilization_workspace.gd::ROUTE_HIT_PX`'s own 6 px, so a way and
## a route are equally easy to hit. With no world on screen to measure a
## pixel-per-cell ratio from, a fixed 1.5 cells, the same fallback.
const PICK_LINE_PX := 6.0
## The same pick for a finger (Edit-from-context on the phone and tablet): half the 44 px touch floor
## (`06-phone.md` section 13), so a line is reachable by a fingertip that lands within a target's radius of it.
## A labelled judgement; used only while `map_overlay.gd::pick_touch` is set, so a mouse pick keeps its 6 px.
const PICK_LINE_TOUCH_PX := 22.0
## The 1.5-cell fallback tolerance used when `px_per_cell` is not positive
## (see `PICK_LINE_PX` above); `engine_picks`' line branch is its only reader.
const PICK_LINE_FALLBACK_CELLS := 1.5
## Preloaded only for its static `way_title()`, so a way hit is titled exactly as
## the CIVIL workspace titles it. Never instantiated here.
const CivilizationWorkspaceScript := preload("res://shell/workspaces/civilization_workspace.gd")
## A way's hit `id` must be unique across its three stores (the Select ▸ list
## and `context_card.gd::_same_hit` compare by kind and id), so each store gets
## its own range; the real `(store, index)` ride on the hit beside it.
const WAY_ID_BASE := {"generated": 0, "sea_lane": 1000000, "manual": 2000000}


## A river described, not named: `river_pick` answers no name (the right dock's River context, which reads
## `river_at`, does show it). Order is the picked
## cell's own Strahler order; the length is Ruling BA's branch, clicked cell to
## where the walk stopped, and the words say where that was.
static func river_title(r: Dictionary) -> String:
	var km := DccUnits.format(float(r.get("km", 0.0)))
	var where := ""
	match String(r.get("terminus", "")):
		"sea":
			where = "%s to the sea" % km
		"lake":
			where = "%s to a lake" % km
		"edge":
			where = "%s, then off the map edge" % km
		_:
			where = "%s, then ends inland" % km
	## Ruling ES follow-up (RR-4): the white water and falls along this branch, from the classifier the map
	## draws with. Both keys are absent when the world cannot say; then there is no clause, never "rapids 0".
	if r.has("rapids") and r.has("falls"):
		where += " · rapids %d · falls %d" % [int(r["rapids"]), int(r["falls"])]
	return "River (order %d, %s)" % [int(r.get("order", 0)), where]


## Turns the overlay's raw gesture dictionary into the provider request:
## copies it and adds `domain`, `armed_tool` and `form`. Never mutates `raw`, and
## never adds `selection`/`draft`/`finalized` (see the header: absent, not defaulted).
func build_request(raw: Dictionary) -> Dictionary:
	var req := raw.duplicate()
	req["domain"] = app.active_domain()
	req["armed_tool"] = app.armed_tool
	req["form"] = "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	req["hits"] = name_landmark_hits(req.get("hits", []))
	if req.has("all_hits"):
		req["all_hits"] = name_landmark_hits(req["all_hits"])
	return req


## The overlay's landmark hits carry no `label` (its `_landmarks` rows hold no name: a generated landmark's name is the
## engine's link name, `landmark_names()`, Ruling EI), so the card headed one `(unnamed) · landmark` and its Select list
## and the phone sheet said the same (found by Ruling IW's drive, 2026-12-06). Returns `hits` with each such hit given
## that link name, the one the Rename row and the vault use. Copies every hit it names (never mutates the overlay's
## rows); a hit the name list does not hold keeps no label, so the card says `(unnamed)` rather than a guess.
func name_landmark_hits(hits: Array) -> Array:
	var names: Array = []
	var out: Array = []
	for h in hits:
		var d: Dictionary = h
		if String(d.get("kind", "")) == "landmark" and String(d.get("label", "")) == "" and app.bridge != null:
			if names.is_empty():
				names = app.bridge.landmark_names()
			var id := int(d.get("id", -1))
			if id >= 0 and id < names.size() and String((names[id] as Dictionary).get("name", "")) != "":
				d = d.duplicate()
				d["label"] = String(names[id]["name"])
		out.append(d)
	return out


## Every provider's rows, merged. Public so a probe can check the merge
## without opening a popup.
func collect(req: Dictionary) -> Array:
	var rows: Array = []
	rows.append_array(GlobalTools.context_actions(app, req))
	for ws in app._workspaces:
		if ws.has_method("context_actions"):
			rows.append_array(ws.context_actions(req))
	rows.append_array(note_rows(req))
	rows.append_array(ask_rows(req))
	rows.append_array(bookmark_rows(req))
	var merged := merge(rows)
	## 3D-5: a request from the 3D view shows the same rows, with the ones that edit the map through a 2D tool disabled
	## and their reason attached (`GlobalTools.row_3d_reason`); a read-only row is untouched.
	if bool(req.get("view3d", false)):
		_lock_for_3d(merged)
	return merged


## Disables, with a reason, every row (and child row) that is a 2D edit (`GlobalTools.row_3d_reason`). Mutates `rows`.
func _lock_for_3d(rows: Array) -> void:
	for r in rows:
		var row: Dictionary = r
		var why := GlobalTools.row_3d_reason(row)
		if why != "":
			row["enabled"] = false
			row["reason"] = why
		if row.has("children"):
			_lock_for_3d(row["children"])


## The Note-tab logic instance the card's Note section asks (`ContextNote.card_rows`). It holds no frame: `resolve`,
## `peek` and `ask_create` need only the shell, so the card works with no Context panel built (the phone).
var _note = null

## CL-3 (Ruling EW item 3): the card's NOTE section. Rows only when the request has exactly ONE hit the vault can bind a
## note to (a settlement, a landmark, a label or an icon): a marker click gives one hit, Select narrows to one, and a touch
## hold's wider pick can add a river or a way beside the marker, which has no note and must not hide the marker's own. With
## two or more bindable hits under the pointer there is no one subject to show a note for, so the section waits until Select
## narrows it (the same rule the card's title follows). No bindable hit, no section (never a disabled row that says nothing
## true). The rows are `ContextNote.card_rows`'s, never built here.
func note_rows(req: Dictionary) -> Array:
	var subject: Dictionary = {}
	for h in req.get("hits", []):
		var kind := String((h as Dictionary).get("kind", ""))
		if not ContextNoteScript.BINDABLE.has(kind) or kind == "faction" or int((h as Dictionary).get("id", -1)) < 0:
			continue
		if not subject.is_empty():
			return []   ## a second bindable hit: no single subject
		subject = {"kind": kind, "id": int((h as Dictionary)["id"])}
	if subject.is_empty():
		return []
	if _note == null:
		_note = ContextNoteScript.new(app)
	return _note.card_rows(subject)


## PC-6 (`PC_SHELL_PROPOSAL.md` 3.5 "Entry points": "the context card gets Ask about this"): ONE row, in the INFO
## section, when the request has exactly one hit of a kind the assistant can be asked about (a settlement, a faction
## or a landmark; the same one-subject rule the note section follows) and the build has an assistant. It is not a note
## row (Ruling FJ keeps the card's one `note.open` entry): it opens Ask, and the row's callable is `DccApp.ask_about`,
## which selects the subject through the one path first. Contacts nothing: only Send does.
const ASK_KINDS := ["settlement", "faction", "landmark"]

## The "Ask about this" row for a tapped point: only when the assistant is available and exactly one askable subject (a
## kind in `ASK_KINDS` with a valid id) was hit. Two subjects, none, or no assistant gives no row. The row only opens the
## assistant on that subject; sending is the panel's Send button alone.
func ask_rows(req: Dictionary) -> Array:
	if app.bridge == null or not app.bridge.llm_api:
		return []
	var subject: Dictionary = {}
	for h in req.get("hits", []):
		var kind := String((h as Dictionary).get("kind", ""))
		if not ASK_KINDS.has(kind) or int((h as Dictionary).get("id", -1)) < 0:
			continue
		if not subject.is_empty():
			return []
		subject = {"kind": kind, "id": int((h as Dictionary)["id"])}
	if subject.is_empty():
		return []
	## No `detail`: a row's detail line is drawn at the card's width and a sentence here widened the card by more than
	## 40 px, which then covered the right dock's last tab row and swallowed the press on it (found by
	## `_pc10modules_probe`'s Recent tab, 2026-11-16). The label says what the row does; Send is the only thing that sends.
	return [{"id": "ask.about", "label": "Ask about this", "section": "info", "enabled": true,
		"callable": func() -> void: app.ask_about(subject)}]


## IA-5 (G-13, proposal 3.2): the Info section's Bookmark row, one of the four doors to `DccApp.toggle_bookmark`. Same
## one-subject rule as `note_rows`, over every `ContextNote.BINDABLE` kind (the bookmarks hold what the vault binds). Two
## bindable hits, or none: no row. The label says which way it toggles; the state is re-read on every card open.
func bookmark_rows(req: Dictionary) -> Array:
	var subject: Dictionary = {}
	for h in req.get("hits", []):
		var kind := String((h as Dictionary).get("kind", ""))
		if not ContextNoteScript.BINDABLE.has(kind) or int((h as Dictionary).get("id", -1)) < 0:
			continue
		if not subject.is_empty():
			return []
		subject = {"kind": kind, "id": int((h as Dictionary)["id"])}
	if subject.is_empty():
		return []
	var marked: bool = app.is_bookmarked(subject)
	return [{"id": "app.toggle_bookmark", "label": "★ Remove bookmark" if marked else "☆ Bookmark", "section": "info",
		"enabled": true, "callable": func() -> void: app.toggle_bookmark(subject)}]


## Stable sort by §4.1 section; provider order kept within a section. An
## unknown section sorts last rather than vanishing, so a typo shows up.
static func merge(rows: Array) -> Array:
	var keyed: Array = []
	for n in rows.size():
		var s: int = SECTIONS.find(String(rows[n].get("section", "")))
		keyed.append([s if s >= 0 else SECTIONS.size(), n, rows[n]])
	keyed.sort_custom(func(a: Array, b: Array) -> bool:
		return a[0] < b[0] if a[0] != b[0] else a[1] < b[1])
	var out: Array = []
	for k in keyed:
		out.append(k[2])
	return out


## Entry point for a context gesture: build the request, collect every
## provider's rows and present them. Remembers both in `last_request` /
## `last_actions`. An empty gesture opens nothing; an empty merge opens nothing
## (`present`).
func resolve(raw: Dictionary) -> void:
	if raw.is_empty():
		return
	last_request = build_request(raw)
	last_actions = collect(last_request)
	present(last_request, last_actions)


## Whether this request is presented by the card (desktop, tablet) rather
## than the phone's `PopupMenu` sheet. Providers gate their CM-2 rows on it.
static func card_form(req: Dictionary) -> bool:
	return String(req.get("form", "")) != "phone"


## Select ▸: the same request, about one object. `all_hits` keeps what the
## pointer was over, so the card's list survives the narrowing.
func reselect(hit: Dictionary) -> void:
	if last_request.is_empty():
		return
	var req := last_request.duplicate()
	req["all_hits"] = last_request.get("all_hits", last_request.get("hits", []))
	req["hits"] = [hit]
	last_request = req
	last_actions = collect(req)
	present(req, last_actions)


## Shows `actions` for `req`: the card on desktop/tablet, the phone sheet on a
## phone. Returns without opening anything when there are no rows (a WORLD
## right-click with no verbs must stay silent). Never filters rows itself on the
## card path; the phone path drops `children`/`param` rows (`_present_phone`).
func present(req: Dictionary, actions: Array) -> void:
	if actions.is_empty():
		return
	if card_form(req):
		if card == null:
			card = ContextCard.new()
			card.setup(app)
			app.add_child(card)
		## Popped-out City Viewer (`OUTSTANDING_WORK.md`, "City map look", the popped-out viewer's card): a request that
		## names a native pop-out in `host_window` is presented INSIDE that window, so the card is on the monitor the pin
		## is on and its anchor is in that window's own coordinates. The one card node follows its request: it is
		## hidden, moved under the window the request names (the app for every other request, exactly as before) and
		## only then opened, so there is never a second card to keep in step.
		var chost: Node = _card_host(req)
		if card.get_parent() != chost:
			card.hide()
			if card.get_parent() != null:
				card.get_parent().remove_child(card)
			chost.add_child(card)
		## `screen_pos` is `map_overlay`'s local space, under the map camera's
		## zoom; the card pops in the viewport `app` is in (the measured
		## correction CX-01's menu made, 2026-09-23).
		var at: Vector2 = app.viewport.overlay.get_global_transform_with_canvas() * Vector2(req["screen_pos"])
		## CL-3's City Viewer half: a request from a window other than the map carries its own `anchor`, already in
		## this viewport's space, because `screen_pos` is the overlay's local space and means nothing there.
		if req.has("anchor"):
			at = req["anchor"]
		## CM-4 (`MAP_CONTEXT_SCOPE.md` §7.1): on the tablet's touch-hold
		## gesture only, the card docks on the side away from the dominant
		## hand rather than always trying the pointer's right side first --
		## `DccSettings.dominant_hand()` defaults "right", so the default dock
		## is "left". Every other presentation (desktop RMB, Q, a tablet's
		## own mouse/pen hover) keeps `_target_rect()`'s plain pointer-relative
		## placement, which still flips at a screen edge either way.
		var dock := ""
		if DccTheme.is_tablet() and String(req.get("source", "")) == "touch":
			dock = "right" if DccSettings.dominant_hand() == "left" else "left"
		## **Found by coordinator review, 2026-09-27.** CM-3's desktop RMB-hold
		## and CM-4's tablet touch-hold open the ring and the card SIDE BY SIDE
		## at the same anchor, but `_target_rect()`'s own offset was a bare
		## 10/6 px -- right for the plain-click, no-ring case (CM-2), and never
		## widened for the two "ring and card together" paths. On the CM-4
		## residual's 96 dp touch ring this put the card overlapping the
		## ring's own lower slots and centre caption (screenshotted); desktop's
		## smaller 60 px ring has the identical defect, just less visibly.
		##
		## `ring_clear` is read off the ring's own LIVE geometry --
		## `debug_state()`'s `radius`/`slot`, never a re-declared constant --
		## and stays 0.0 whenever no ring is open beside this card, which keeps
		## CM-2's plain-click placement byte-for-byte unchanged. `radius +
		## slot * 0.5` is "the farthest any slot's own bounding square reaches
		## from centre", the same first two terms `radial_ring.gd::
		## _clamp_centre()` already computes into its own `pad` -- reused
		## rather than a new formula, without that function's trailing
		## `+ 40.0` (which clears the ring/caption of the SCREEN edge, a
		## different concern from clearing the card).
		##
		## Overlap follow-up, same review (`OUTSTANDING_WORK.md`: "the context
		## card can overlap an open sub-ring"): a sub-ring re-centres on its own
		## parent slot (`radial_ring.gd::_open_sub()`), reaching past this
		## top-level footprint toward the card -- `_ring_clearance()` below
		## also reads its live centre-x and `radius + slot * 0.5` whenever one
		## is open, so the card can be opened with a sub-ring already showing.
		## The sub-ring can also open LATER, after this card is already on
		## screen (a hold-then-drag-to-a-children-slot never reopens the card) --
		## `_sync_card_ring_clear()` is what reacts to that; it is called from
		## every ring path that can call `radial_ring.gd::_open_sub()`
		## (`ring_release()`, `ring_click()`, `ring_key_release()`, and now
		## `ring_pointer()` too -- the continuous nested flick lets a drag alone
		## reach `_open_sub()`, CM-3 residual), not from here.
		var cc := _ring_clearance()
		card.open(req, actions, at, reselect, dock,
			float(cc["ring_clear"]), float(cc["sub_x"]), float(cc["sub_clear"]), float(cc["ring_down"]))
		## F35: the desktop right-click drops the same sample pin the phone's long-press does (`map_overlay.gd::
		## drop_sample_pin`), where the request points, and it goes when the card closes. One-shot, connected after
		## `open()` so a reopen's own hide cannot clear the pin just dropped.
		if String(req.get("source", "")) == "mouse" and not req.has("anchor") and not DccTheme.is_touch() and app.viewport != null:
			var ov = app.viewport.overlay
			ov.drop_sample_pin(float(req["gx"]), float(req["gy"]))
			card.popup_hide.connect(ov.clear_sample_pin, CONNECT_ONE_SHOT)
		return
	_present_phone(req, actions)


## The node the card is presented under for `req`: the native pop-out `req["host_window"]` names while it is still a
## visible, native, live window (a window that docked or closed since the request was built falls back), else the app.
## Never null. A phone or tablet never pops out, so for them this is always the app.
func _card_host(req: Dictionary) -> Node:
	var w = req.get("host_window", null)
	if w is Window and is_instance_valid(w) and (w as Window).visible and not (w as Window).is_embedded() \
			and (w as Window).is_in_group(PopoutHost.GROUP):
		return w
	return app


## Phone presentation: drops card-only rows (`children`, `param`) -- except a submenu row that carries `phone_jump`
## (MS-5, `MOBILE_SHELL_PROPOSAL.md` section 5: "a submenu row becomes a jump"), which stays as one plain row whose
## callable is that jump and whose label ends in a chevron -- tries the
## CM-5 peek sheet via `app.phone_present_peek_card`, and only falls back to a
## styled `PopupMenu` when the shell has no phone chrome (probe harnesses).
## Disabled rows keep their `reason` as the tooltip (§4.2). Must keep
## `last_actions` equal to what is displayed, because `_on_id` indexes it.
func _present_phone(req: Dictionary, all_actions: Array) -> void:
	var actions: Array = []
	for a in all_actions:
		var row: Dictionary = a
		if row.has("children") and row.get("phone_jump") is Callable:
			## MS-5: a submenu has no second level on the sheet, so the row jumps to where its choices live instead.
			## A copy, so `last_request`'s own rows (and the desktop card's) keep their children.
			var jump := row.duplicate()
			jump.erase("children")
			jump["chip_label"] = String(row.get("label", ""))
			jump["label"] = "%s ›" % String(row.get("label", ""))
			jump["callable"] = row["phone_jump"]
			actions.append(jump)
		elif not (row.has("children") or row.has("param")):
			actions.append(row)
	last_actions = actions
	if actions.is_empty():
		return
	## CM-5: the peek/half sheet, the phone's own noun surface since Ruling
	## AX F1. `on_dismiss` clears `map_overlay.gd`'s sample pin whenever the
	## sheet closes by the user's own action (never on a mere re-resolve --
	## `PhoneMenu.close()` skips the callback for exactly that reason).
	if app.has_method("phone_present_peek_card"):
		var overlay = app.viewport.overlay if app.viewport != null else null
		var on_dismiss := func() -> void:
			if overlay != null:
				overlay.clear_sample_pin()
		if bool(app.phone_present_peek_card(req, actions, reselect, on_dismiss)):
			return
	if popup == null:
		popup = PopupMenu.new()
		DccWidgets.style_popup(popup)
		popup.id_pressed.connect(_on_id)
		app.add_child(popup)
	popup.clear()
	var prev := ""
	for n in actions.size():
		var a: Dictionary = actions[n]
		var sec := String(a.get("section", ""))
		if n > 0 and sec != prev:
			popup.add_separator()
		prev = sec
		popup.add_item(String(a["label"]), n)
		var idx := popup.get_item_index(n)
		if not bool(a.get("enabled", true)):
			popup.set_item_disabled(idx, true)
			popup.set_item_tooltip(idx, String(a.get("reason", "")))
	var title := "Here"
	for a in actions:
		if (a as Dictionary).has("header"):
			title = String(a["header"])
			break
	if app.phone_present_popup(popup, title,
			"Map · cell %d, %d" % [int(req["gx"]), int(req["gy"])]):
		return
	## `screen_pos` is `map_overlay`'s local space, under the map camera's
	## zoom; an embedded `PopupMenu` pops in the main viewport's space
	## (`civilization_workspace.gd`'s own measured correction, 2026-09-23).
	popup.position = Vector2i(app.viewport.overlay.get_global_transform_with_canvas() * Vector2(req["screen_pos"]))
	popup.reset_size()
	popup.popup()


## `PopupMenu` fallback handler: runs the chosen row's callable. Ignores an
## out-of-range id and any disabled row, so a disabled item can never fire.
func _on_id(id: int) -> void:
	if id < 0 or id >= last_actions.size():
		return
	var a: Dictionary = last_actions[id]
	if not bool(a.get("enabled", true)):
		return
	(a["callable"] as Callable).call()


## ── MS-1 S4.6: the surfaces across a class swap ──────────────────────────────────────────────────────────────
##
## This object survives a swap (`S4_INVENTORY.md` section 2.2: it is a `RefCounted` made once by `_wire_selection()`),
## but the two nodes it builds lazily do not stay valid for the new class: the ring's touch figures are computed once at
## `setup()` and only ever scale UP (`radial_ring.gd::_apply_touch_scale()`), and the card's own `_m()` figures and
## chrome were drawn for the class of its last `open()`. So a swap **frees** the ring, the card and the phone's fallback
## `PopupMenu` (`represent_free()`) and they are built again, lazily, for the new class. Three calls, in the order
## `DccApp._remount_composition()` runs them: capture before the unmount, free, restore after the mount.
##
## **What a real swap does with an OPEN surface, and what the carry is for.** An open ring or card holds a real swap:
## `DccApp._app_quiescent_blockers()` reports "a context card is open" while `_context_surface_depth` is above 0 (S4.1;
## the ring and the card each add one), so the swap waits until the user has finished with it, and nothing open is carried.
## What every real swap has is a CLOSED ring or card that was built for the old class, and that is what the free is for
## (a ring left alive keeps its tablet figures on a phone: `_apply_touch_scale()` only scales up). The carry covers the
## paths that bypass the gate: a direct `_remount_composition()` (the probes, and any caller that has already decided),
## and a surface that opened between the gate's last look and the capture. A subject is data (`last_request`) and the
## rows are collected again, so the carry never holds a callable bound to a freed node.

## What the swap carries, as data. **The card's subject**: `last_request`, the request the card (or the phone's peek
## sheet) was resolved from (the point, the hits under it, the picked hit if Select narrowed it, the source). Not the
## card's own filter text, expanded sub-lists or a stepped parameter: those are the card's, and a card is one
## decision's worth of surface (reopened by a long-press). **The ring** if one is open and drawn
## (`radial_ring.gd::represent_capture()`). `{}` when neither is open. Reads only; never emits.
func represent_capture() -> Dictionary:
	var bag := {}
	if ring != null and is_instance_valid(ring):
		var rb: Dictionary = ring.represent_capture()
		if not rb.is_empty():
			bag["ring"] = rb
			bag["ring_press_local"] = _ring_press_local
	var card_open: bool = card != null and is_instance_valid(card) and card.visible
	var pm = app.get("_phone_menu")
	var sheet_open: bool = pm != null and is_instance_valid(pm) and pm.has_method("peek_card_is_open") 		and bool(pm.call("peek_card_is_open"))
	if (card_open or sheet_open) and not last_request.is_empty():
		bag["subject"] = last_request.duplicate(true)
	return bag


## Closes and frees the ring, the card and the fallback popup, closes the phone's peek sheet, and forgets them (`ring`, `card` and `popup` are null
## until the next presentation builds them for the class then current). Each is closed BEFORE it is freed, on purpose:
## `radial_ring.gd::close()` and the card's `hide()` (its `popup_hide`) are what release the world pause
## (`pause_for_context_surface()` is ref-counted by the surfaces that opened), and freeing an open one would leave the
## count one too high for good. `last_request` and `last_actions` are kept: they are data, and `represent_capture()`
## has already read them. Idempotent.
func represent_free() -> void:
	if ring != null and is_instance_valid(ring):
		ring.close()
		ring.free()
	ring = null
	if card != null and is_instance_valid(card):
		card.hide()
		card.free()
	card = null
	if popup != null and is_instance_valid(popup):
		popup.hide()
		popup.free()
	popup = null
	## The phone's peek sheet is part of the composition that is about to be freed, and it holds one share of the same pause
	## (`phone_menu.gd`: `peek_card()` pauses, `close()` and a dismiss resume). Freed while open it would leave the count one too
	## high for good (found by `_ms1swap_probe.gd --leg ringcard`: depth 2 after a phone to tablet swap with only a card open).
	## `close()`, not a dismiss: the shell replacing one overlay with another does not fire the sheet's own dismiss callback.
	var pm = app.get("_phone_menu")
	if pm != null and is_instance_valid(pm) and pm.has_method("peek_card_is_open") and bool(pm.call("peek_card_is_open")):
		pm.call("close")


## The restore half, after the new composition is mounted and its workspaces exist (`collect()` asks them). The ring
## first (so the card's placement clears it, `_ring_clearance()`), and only off the phone, which has no ring. The ring is
## armed in its open form at the same centre and then given its flags back (`radial_ring.gd::represent_restore()`); the
## card or sheet is the ordinary `resolve()` of the carried subject, so the new class draws it in its own form (a
## tablet's card where a phone had its peek sheet, and the reverse) and the rows are collected again from the new
## workspaces, never carried as callables bound to freed nodes.
func represent_restore(bag: Dictionary) -> void:
	if bag.has("ring") and not DccTheme.is_phone():
		_ring_press_local = bag.get("ring_press_local", Vector2.ZERO)
		var rb: Dictionary = bag["ring"]
		_ensure_ring().arm(rb["centre"], ring_collect(ring_domain_req()), true, QuickBarRing.dock_items(app))
		ring.represent_restore(rb)
	if bag.has("subject"):
		resolve(bag["subject"])


## ── The ring (CM-3, `MAP_CONTEXT_SCOPE.md` §5, §6, §9.1) ─────────────────────
##
## The ring needs none of `resolve()`'s machinery above: it never touches
## `hits`, never picks an object, and has no phone form (desktop-only, §6).
## Its request is exactly the three fields §5.1's table actually reads --
## `ring_domain_req()` -- and its rows come from a parallel provider contract,
## `ring_slots(req) -> Dictionary` (workspaces) and `GlobalTools.
## ring_cardinals(app, req) -> Dictionary`, merged by direction (`ring_
## collect()`) rather than by section (there are no sections on a compass).
##
## `map_overlay.gd` never imports this file or `radial_ring.gd`: it is handed
## five plain `Callable`s (`set_ring_callbacks`, mirroring the existing
## `set_context_pick_resolver` pattern) and calls whichever one applies to the
## raw pointer/button event it just saw. That keeps every timing decision
## (§6's flick/hold/sticky table) inside `radial_ring.gd`'s own state machine,
## reachable from exactly one file, rather than re-derived at each call site.

## The card's own obstacle geometry to clear, read off the ring's LIVE state
## (never a re-declared constant, `MISTAKES.md`'s preflight rule) -- `{}`'s
## worth of zeros when no ring is open, so `present()`'s plain-click path is
## unaffected. `sub_x`/`sub_clear` stay 0.0 unless a sub-ring is ALSO open
## (`debug_state()`'s own `sub_open`); `context_card.gd::_target_rect()`'s own
## doc has the "x-range clears both obstacles' shapes" proof this feeds.
func _ring_clearance() -> Dictionary:
	if ring == null or not ring.is_open():
		return {"ring_clear": 0.0, "sub_x": 0.0, "sub_clear": 0.0, "ring_down": 0.0}
	var rs := ring.debug_state()
	## CQ-4: the dock hangs below the disc and can be wider than the slot ring on a touch ring, so the
	## card clears whichever reaches further sideways. `dock_half_w` is 0.0 for the shipped empty dock
	## (and is 0 while a sub-ring hides it), which leaves `ring_clear` exactly as it was.
	var out := {
		"ring_clear": maxf(float(rs.get("radius", 0.0)) + float(rs.get("slot", 0.0)) * 0.5,
			float(rs.get("dock_half_w", 0.0)) if int(rs.get("dock_count", 0)) > 0 and not bool(rs.get("sub_open", false)) else 0.0),
		"sub_x": 0.0, "sub_clear": 0.0, "ring_down": 0.0,
	}
	## CQ-5: how far the footprint reaches BELOW the ring's centre, the dock's bottom edge included, for the card's
	## vertical fallback (`context_card.gd::_target_rect`). Read off the dock's live rects, never a constant.
	out["ring_down"] = float(out["ring_clear"])
	var drs: Array = rs.get("dock_rects", [])
	if not drs.is_empty():
		out["ring_down"] = maxf(float(out["ring_down"]), (drs[drs.size() - 1] as Rect2).end.y - (rs.get("centre", Vector2.ZERO) as Vector2).y)
	if bool(rs.get("sub_open", false)):
		var sc: Vector2 = rs.get("sub_centre", Vector2.ZERO)
		out["sub_x"] = sc.x
		out["sub_clear"] = float(rs.get("sub_radius", 0.0)) + float(rs.get("sub_slot_size", 0.0)) * 0.5
	return out


## Called from every ring path that can reach `radial_ring.gd::_open_sub()`
## (`release()`, via `ring_release()`/`ring_click()`; `q_release()`, via
## `ring_key_release()`; `pointer()`, via `ring_pointer()` -- the continuous
## nested flick, CM-3 residual) -- the only transition the card needs to react to
## once it is already open (`radial_ring.gd` never closes a sub-ring without
## closing the whole ring, so there is no "sub closed, ring still open" case).
## A no-op when the card is not showing, or when nothing actually changed
## (`context_card.gd::set_ring_clear()`'s own early return).
func _sync_card_ring_clear() -> void:
	if card == null or not card.visible:
		return
	var cc := _ring_clearance()
	card.set_ring_clear(float(cc["ring_clear"]), float(cc["sub_x"]), float(cc["sub_clear"]), float(cc["ring_down"]))


## Lazily builds the ring node and wires `hold_fired` and `hover_entered`;
## returns the existing one afterwards. The ring is parented to `app`, never to the overlay.
func _ensure_ring() -> RadialRing:
	if ring == null:
		ring = RadialRing.new()
		ring.setup(app)
		ring.hold_fired.connect(_on_ring_hold_fired)
		## §7.1's own table: "a `tool_arm` pulse on crossing into a slot" --
		## fired for every hover change, desktop or touch alike; `app._haptic()`
		## is itself a no-op off Android/iOS; no separate desktop guard needed.
		ring.hover_entered.connect(_on_ring_hover_entered)
		app.add_child(ring)
	return ring

## No `hits`, no `gx`/`gy`: the ring arms a tool, it never acts on a picked
## object (§5.1's own table has no per-object row anywhere on it).
func ring_domain_req() -> Dictionary:
	return {
		"domain": app.active_domain(),
		"armed_tool": app.armed_tool,
		"finalized": app.bridge != null and app.bridge.has_world and app.bridge.is_finalized(),
	}

## Every provider's ring rows, merged into the 8-slot compass: `GlobalTools.
## ring_cardinals` first (N/E/S/W, identical in every domain, §5.1), then
## each workspace's own `ring_slots(req)` (its NW/NE/SE/SW) over it. Public so
## a probe can ask what a domain's compass looks like without opening a ring.
func ring_collect(req: Dictionary) -> Dictionary:
	var slots := GlobalTools.ring_cardinals(app, req)
	for ws in app._workspaces:
		if ws.has_method("ring_slots"):
			var diag: Dictionary = ws.ring_slots(req)
			for dir in diag:
				slots[dir] = diag[dir]
	_append_shared_pins(slots, String(req.get("domain", "")))
	_apply_replacements(slots, String(req.get("domain", "")))
	return slots

## Ruling FL item 2b: puts a user's pin in place of a diagonal's built-in slot, for each diagonal the user replaced
## (`DccSettings` `replace`). Runs AFTER `_append_shared_pins()` so a replaced diagonal's shared pins are simply
## not drawn (they stay stored and come back with the built-in). Only the four diagonals can change: the cardinals
## (N, E, S, W) are global and fixed. A no-op, with no command index built, while nothing is replaced, which is the
## shipped state, so the default ring is unchanged (`_quickbar_ringid_probe`). `QuickBarRing.replacement_item()`
## resolves the pin against a fresh index, so a pin whose command vanished shows as unavailable rather than being
## dropped, and removing the replacement in the Customise window puts the built-in slot back.
func _apply_replacements(slots: Dictionary, domain: String) -> void:
	if domain == "" or (DccSettings.quick_bar_value("replace") as Dictionary).is_empty():
		return
	var idx: CommandIndex = null
	for dir in QuickBarRing.DIAGONALS:
		var pin := DccSettings.quick_bar_replace_pin(QuickBarRing.share_key(domain, dir))
		if pin.is_empty() or not slots.has(dir):
			continue
		if idx == null:
			idx = CommandIndex.new()
			idx.build(app, app.bridge)
		slots[dir] = QuickBarRing.replacement_item(app, idx, pin, slots[dir] as Dictionary)

## CQ-4 (`CUSTOM_QUICK_BAR_SCOPE.md` s.4.3): appends the user's pins AFTER the built-in children of
## each diagonal that already has a sub-ring (`children`). The compass stays eight slots and the
## built-in children are never moved, replaced or dropped; a leaf diagonal (no `children` key) is
## never converted, and a diagonal whose built-ins already fill the ring takes nothing
## (`QuickBarRing.allowance`). A no-op, with no command index built, while nothing is shared.
func _append_shared_pins(slots: Dictionary, domain: String) -> void:
	if domain == "" or (DccSettings.quick_bar_value("share") as Dictionary).is_empty():
		return
	var idx: CommandIndex = null   ## built once, on the first diagonal that has pins to resolve
	for dir in QuickBarRing.DIAGONALS:
		var row: Dictionary = slots.get(dir, {})
		if row.is_empty() or not row.has("children"):
			continue
		var built: Array = row["children"]
		if idx == null and not (DccSettings.quick_bar_share_pins(QuickBarRing.share_key(domain, dir)).is_empty()):
			idx = CommandIndex.new()
			idx.build(app, app.bridge)
		var extra := QuickBarRing.shared_children(app, domain, dir, built.size(), idx)
		if not extra.is_empty():
			row["children"] = built + extra

## `map_overlay.gd`'s RMB press: local space, converted the same way
## `present()` converts a card's `screen_pos` above.
func ring_press(local_pos: Vector2) -> void:
	_ring_press_local = local_pos
	var at: Vector2 = app.viewport.overlay.get_global_transform_with_canvas() * local_pos
	_ensure_ring().arm(at, ring_collect(ring_domain_req()), false, QuickBarRing.dock_items(app))

## CM-3 residual, continuous nested flick: `radial_ring.gd::pointer()` can now
## call its own `_open_sub()` directly (dragging PAST a `▸` slot, §5.2 rule 2),
## not only through a release -- so this is now a FOURTH path that can reach
## `_open_sub()`, beside the three `_sync_card_ring_clear()`'s own doc comment
## already names. Synced unconditionally, same as those three: a card open
## beside a still-hold ring (§6's third row) must not keep clearing space for
## a top-level ring once a drag has re-centred it onto a sub-ring, and this is
## the only call site that can see that transition happen mid-gesture.
func ring_pointer(local_pos: Vector2) -> void:
	if ring == null:
		return
	ring.pointer(app.viewport.overlay.get_global_transform_with_canvas() * local_pos)
	_sync_card_ring_clear()

## Returns whether the ring was open for this release (so `map_overlay.gd`
## knows not to fall through to the card's own click path) -- runs the picked
## callable, if any, before returning.
func ring_release() -> bool:
	if ring == null:
		return false
	var was_open := ring.is_open()
	var cb: Callable = ring.release()
	## `ring.release()` is one of the two paths that can call `radial_ring.gd::
	## _open_sub()` (a `children` slot's release opens a sub-ring rather than
	## returning a valid `cb`) -- sync unconditionally, not only in the
	## `cb.is_valid()` branch below.
	_sync_card_ring_clear()
	if cb.is_valid():
		cb.call()
	return was_open

## The sticky-ring click path (a plain LMB press while the ring is open and
## sticky). Returns true unconditionally: `map_overlay.gd` only calls this
## once `ring_is_open()` already said yes, so the click is always the ring's
## to consume rather than the armed tool's.
func ring_click(local_pos: Vector2) -> bool:
	if ring == null:
		return false
	var at: Vector2 = app.viewport.overlay.get_global_transform_with_canvas() * local_pos
	var cb: Callable = ring.click_at(at)
	## `click_at()` re-aims and calls `release()` -- the same `_open_sub()` path
	## as `ring_release()` above, same unconditional sync.
	_sync_card_ring_clear()
	if cb.is_valid():
		cb.call()
	return true

## A left press at viewport position `at` that lands on a part of the sticky ring which hangs over a control
## other than the map overlay (a dock panel): `app.gd::_input` calls this before the GUI routes the press, so
## the ring, which is drawn on top, also receives the click. Returns true when it consumed the press.
func ring_click_over_part(at: Vector2) -> bool:
	if ring == null or not ring.hits_part(at):
		return false
	var cb: Callable = ring.click_at(at)
	_sync_card_ring_clear()
	if cb.is_valid():
		cb.call()
	return true

## Whether a ring is currently showing; `map_overlay.gd` asks this before
## deciding whether a click belongs to the ring or the armed tool.
func ring_is_open() -> bool:
	return ring != null and ring.is_open()

## Esc, while the ring is open (`app.gd`'s `_unhandled_key_input`): closes the
## ring only, same rule §9.4 gives the card ("An open surface never commits or
## discards a draft by being dismissed").
func ring_close() -> void:
	if ring != null:
		ring.close()

## Q key-down (`app.gd`). `pos` is `map_overlay.gd`'s own last-tracked mouse
## position, local space -- "Ring at the cursor" (§6), not at whatever the
## RMB press point happened to be.
func ring_key_press(local_pos: Vector2) -> void:
	if ring != null and ring.is_open():
		return
	var at: Vector2 = app.viewport.overlay.get_global_transform_with_canvas() * local_pos
	_ring_press_local = local_pos
	_ensure_ring().arm(at, ring_collect(ring_domain_req()), true, QuickBarRing.dock_items(app))

## Q key-up. Returns true when the key event should count as handled: either
## it picked something, or the ring is (still) open, sticky, waiting for a
## click -- see `radial_ring.gd::q_release()`'s own doc for why a second
## key-up while sticky is a no-op rather than a second resolve.
func ring_key_release() -> bool:
	if ring == null:
		return false
	var cb: Callable = ring.q_release()
	## `q_release()` calls `release()` -- the same `_open_sub()` path, same
	## unconditional sync, before either return below.
	_sync_card_ring_clear()
	if cb.is_valid():
		cb.call()
		return true
	return ring.is_open()

## The still-hold firing (`radial_ring.gd`'s own `hold_fired` signal, §6's
## third row): the ring is now visible and sticky; open the card beside it,
## through the exact same `resolve()` the click path uses -- never a second
## card-opening path. Needs the real pick-driven request (`hits` included),
## which only `map_overlay.gd::request_at()` can build, so this is the one
## place the ring reaches back into the overlay's own picking machinery.
func _on_ring_hold_fired() -> void:
	var req: Dictionary = app.viewport.overlay.request_at(_ring_press_local, "mouse")
	if not req.is_empty():
		resolve(req)

## CM-4 (`MAP_CONTEXT_SCOPE.md` §7.1, CM-4): the tablet's touch-hold, called
## by `map_overlay.gd` once ITS OWN 500 ms still-hold timer fires (that timer
## already did the waiting §7.1 asks for, so this opens full and immediately --
## `arm(..., true)` is the same "no flick delay" branch Q's press uses, not a
## second hold timer stacked on top of the first). The card opens alongside it
## through the same `resolve()` every other presenter uses -- never a second
## card-opening path, same rule `_on_ring_hold_fired()` above follows for the
## desktop RMB hold. `local_pos` is `map_overlay.gd`'s own local space, the
## same conversion `ring_press()` uses.
func ring_touch_open(local_pos: Vector2) -> void:
	_ring_press_local = local_pos
	var at: Vector2 = app.viewport.overlay.get_global_transform_with_canvas() * local_pos
	_ensure_ring().arm(at, ring_collect(ring_domain_req()), true, QuickBarRing.dock_items(app))
	app._haptic("sample")   ## §7.1's own table: "sample haptic pulse (the table has it)"
	var req: Dictionary = app.viewport.overlay.request_at(local_pos, "touch")
	if not req.is_empty():
		resolve(req)

## Haptic pulse (`tool_arm`) on every ring hover change; see `_ensure_ring`.
func _on_ring_hover_entered() -> void:
	app._haptic("tool_arm")
