extends VBoxContainer
class_name Workspace

## Base for the five domain workspaces (`DCC_SHELL_SPEC.md` §3).
##
## A workspace owns one domain's left-dock panel and, where §6 gives it one, a
## right-dock contribution. It reads world state through `bridge` and never
## holds a `WorldGen`. It draws using `DccWidgets` only, which is what keeps
## the five-level disclosure grammar honest -- there is nothing deeper to call.
##
## Subclasses override `_build`. `setup` is called once, after the panel is in
## the tree, so `_build` may safely add children.

## The shell, set by `setup()`; null in a probe that builds a workspace bare, so
## every use here is guarded.
var app: DccApp
## The engine bridge, set by `setup()`. Workspaces read world state through it
## and never hold a `WorldGen`.
var bridge: EngineBridge

## L2 categories are accordion siblings; this array ties them together so
## opening one closes the rest. One array per workspace, per §3's rule that L2
## state persists *per domain*.
var categories: Array = []

## Which domain's dock this panel is -- `"world"` / `"civilization"` /
## `"cartography"`. Written by `DccShell.register_workspace()`, which is the one
## call that knows the pairing; empty until then, and `apply_mode()` is a no-op
## while it is, so a workspace instantiated bare by a probe is unaffected.
##
## Deliberately not `app.active_domain()`: that answers *which dock is on
## screen*, and each of the three is off screen two thirds of the time.
var domain_id := ""

## Records which domain's dock this panel is. Called once by
## `DccShell.register_workspace()`; until then `apply_mode()` and the floor logic
## are no-ops.
func bind_domain(id: String) -> void:
	domain_id = id

## -- `04-left-dock.md` §3's gate ----------------------------------------------
##
## Hide every category header this mode does not render, show the rest, and make
## sure one of the survivors is open.
##
## `DccShell.RAIL_NODES`' `shows` key is the whole table and its header block is
## the reasoning; the short version is that §3 gates exactly one node --
## `world/b`, the Sculpt block -- and every other node returns `[]`, which means
## *ungated*, which means this function shows all of them. **`[]` is not "hide
## everything":** nine nodes of ten carry no `shows` at all, and reading an
## absent allow-list as an empty one would blank nine docks.
##
## The header, its body and the rule under it are one `VBoxContainer` --
## `DccWidgets.category()` builds `wrap` and puts all three in it -- so hiding
## `body.get_parent()` takes the row and its divider together. Hiding the body
## alone would leave a header that cannot be opened and a hairline under it.
##
## Reached from `DccShell._select_domain()` and from nowhere else, which is the
## point: that is the single choke point `select_domain()`,
## `select_domain_mode()`, `select_domain_category()`, `Window ▸ Workspace`, the
## phone tabs and every in-shell jump button all pass through, so there is no
## transition into a gated mode that can arrive without the gate having run.
func apply_mode(mode: String) -> void:
	if domain_id.is_empty():
		return
	var shows: Array = DccShell.mode_shows(domain_id, mode)
	for e: Dictionary in categories:
		var wrap := _category_wrap(e)
		if wrap != null:
			wrap.visible = shows.is_empty() or shows.has(String(e.get("title", "")))
	_enforce_open_floor()

## The `VBoxContainer` holding one category's header, body and divider.
func _category_wrap(e: Dictionary) -> Control:
	var body: Control = e.get("body")
	if body == null or not is_instance_valid(body):
		return null
	return body.get_parent() as Control

## Whether this mode currently renders `title` at all. `open_category()` uses it
## to tell "no such category" (a stale pointer, and a warning) apart from "that
## category is behind a mode switch" (navigation, and a mode write).
func category_visible(title: String) -> bool:
	for e: Dictionary in categories:
		if String(e.get("title", "")) == title:
			var wrap := _category_wrap(e)
			return wrap != null and wrap.visible
	return false

## One visible category is always open **in a dock the floor is for**, and
## `_floor_applies()` is the whole of which docks those are. Such a dock can
## reach zero two ways -- the mode's own body was closed when the user left it,
## or `_toggle_category()` re-collapsed the one open header -- and both leave a
## dock of headings with nothing under them, which reads as an empty domain
## rather than a closed accordion.
##
## The floor is `floor_category()` when that category is currently rendered, and
## *the first visible category* otherwise. Both halves are needed and neither is
## redundant: CIVIL names `Landmarks`, which is `04-left-dock.md` §6's own rule
## (*"Landmarks is the floor -- one category is always open, and it is never
## zero"*) and is **not** the first CIVIL category built (`Civilizations` is), so
## a pure build-order floor would open the wrong one; while WORLD `b` renders one
## category and names no floor, so a pure named floor would have nothing to open.
##
## The named floor is skipped when the mode hides it, which is why this cannot
## re-open a gated category behind the gate's back.
##
## **Does nothing where the dock does not need a floor** -- see
## `_floor_applies()`, which is the whole of that judgement.
func _enforce_open_floor() -> void:
	if not _floor_applies():
		return
	var first: Dictionary = {}
	var named: Dictionary = {}
	var want := floor_category()
	for e: Dictionary in categories:
		var wrap := _category_wrap(e)
		if wrap == null or not wrap.visible:
			continue
		if first.is_empty():
			first = e
		if not want.is_empty() and String(e.get("title", "")) == want:
			named = e
		if (e["body"] as Control).visible:
			return
	var pick: Dictionary = named if not named.is_empty() else first
	if not pick.is_empty():
		DccWidgets._toggle_category(pick, categories)

## Whether this dock, **as it stands right now**, is one the floor is for.
##
## Two independent reasons, and neither implies the other:
##
## - the domain **names** a floor category, which is `04-left-dock.md` §6's
##   unconditional rule for CIVIL (*"Landmarks is the floor -- one category is
##   always open, and it is never zero"*). CIVIL gates in no mode, so nothing
##   below would ever fire for it;
## - the **current mode** gates -- `DccShell.mode_shows()` non-empty -- which is
##   §3's reason: a mode that hides headers can leave the dock a single heading
##   with nothing under it.
##
## **Scoped to the mode, corrected 2026-09-05.** It used to be scoped to the
## *domain*: `setup()` wired the floor for any domain `domain_gates()` was true
## of, and `apply_mode()` called it unconditionally, so WORLD ▸ Generation
## pipeline -- nine headers on screen, gating nothing -- re-opened a header the
## user had just closed. The comment beside the wiring already said that was not
## its job (*"a floor is a behaviour change to a dock that does not need one:
## CARTO has ten headers and closing them all is a legible state there"*); nine
## is not ten, and `a` is not a gated dock. `domain_gates()` is the right
## question for *"wire the signal at all"* and the wrong one for *"floor this
## press"*, and both call sites now ask this instead.
##
## The mode comes from `DccShell._domain_mode` through `active_mode()` rather
## than from `apply_mode()`'s argument, because that argument is a copy of the
## same field and this one is right from the first frame: `_domain_mode` is
## seeded from `RAIL_NODES` at declaration, while `apply_mode()` has not
## necessarily run when the first header press arrives.
##
## The second half returns false with no `app`, or before `bind_domain()` --
## probes construct workspaces bare, and the honest answer for a dock with no
## shell behind it is "do not move anything". The first half still holds there:
## a `floor_category()` is a property of the subclass, not of the shell, so a
## bare CIVIL panel floors exactly as it did before this function existed.
func _floor_applies() -> bool:
	if not floor_category().is_empty():
		return true
	if domain_id.is_empty() or app == null or not app.has_method("active_mode"):
		return false
	return not DccShell.mode_shows(
		domain_id, String(app.call("active_mode", domain_id))).is_empty()

## The category this dock falls back to when every header is closed, or `""` for
## *"whichever is rendered first"*. Overridden by CIVIL alone, per §6.
##
## Non-empty is also *"this domain always has a floor"* -- see `_floor_applies()`,
## which reads it as the §6 half of that question.
func floor_category() -> String:
	return ""

## The shortest distance from `p` to the polyline `pts` (grid-space, either
## coordinate system as long as both arguments share one) -- a single point
## is a zero-length "segment" from itself to itself, which the loop below
## already degenerates to correctly rather than needing a special case.
## Empty `pts` is an infinite distance (a miss, never a false hit).
##
## Shared by CIVIL's route pick and WORLD's sculpt-stamp pick
## (`MAP_CONTEXT_SCOPE.md` §9.2), so the two card providers hit-test a
## captured polyline the same way rather than each carrying their own copy.
static func point_to_polyline_distance(p: Vector2, pts: PackedVector2Array) -> float:
	if pts.is_empty():
		return INF
	if pts.size() == 1:
		return p.distance_to(pts[0])
	var best := INF
	for i in pts.size() - 1:
		best = minf(best, Geometry2D.get_closest_point_to_segment(p, pts[i], pts[i + 1]).distance_to(p))
	return best

## **The gate for a handler a CLICK or a DRAG reaches directly** (found-bug sweep G2 and arming-panics sweep,
## 2026-10-11), for a panel of bridge `b` in shell `a`. WORLD's sculpt and paint handlers and the right dock's stamp
## and History rows stay clickable across a Generate (a draft survives one), and the map context card reaches the same
## handlers from a card built while idle; while a worker holds the `WorldGen` every engine call they make is the
## `Gd<T>::bind() failed` panic, so the handler must refuse itself.
##
## Returns `true` when the caller must STOP (a generation or landmark run is in flight) and says so in the status bar,
## naming what was not done, so a refused click is never silent. A write is SKIPPED, not queued: replaying a stale click
## after the run would apply it to a different world. Returns `false` (go ahead) otherwise, and for a null bridge. Never
## call an engine `#[func]` before it; never use it for a read (reads use the deferred-rebuild gates).
static func engine_busy(b: EngineBridge, a: DccApp, what: String) -> bool:
	if b == null or not b.generating:
		return false
	if a != null:
		a.set_status("hint", "Not done: %s -- the world is generating. Try again when it finishes." % what, "warn")
	return true

## A category-level expander with a section's geometry: its heading and its rows 14 px in from the body's edge
## (`DccWidgets.section()`'s own inset) like the `§` sections beside it. A bare `DccWidgets.group()` with a *category*
## as its parent draws flush against the dock edge, a whole inset left of every heading around it (measured by
## `_cartocensus_probe.gd` before Ruling L: heading_x 0 against section_x 14), and a group nested in a section takes 10
## more than this. Returns the same body `group()` returns, with the same refresh owner: presentation only. Ruling L's
## category-level expanders in CIVIL, CARTO, WORLD and the ways panel all come through here.
static func category_expander(parent: Control, title: String, open: bool = true) -> VBoxContainer:
	var pad := MarginContainer.new()
	pad.add_theme_constant_override("margin_left", 14)
	parent.add_child(pad)
	var col := VBoxContainer.new()
	pad.add_child(col)
	var body := DccWidgets.group(col, title, open)
	(body.get_parent() as MarginContainer).add_theme_constant_override("margin_left", 0)
	return body

## Stores the shell and bridge, calls the subclass's `_build()` and, for a domain
## that gates in some mode, wires every category header to the open-floor rule
## (see the comment in the body). Call once, after the panel is in the tree.
func setup(a: DccApp, b: EngineBridge) -> void:
	app = a
	bridge = b
	add_theme_constant_override("separation", 0)
	size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_build()
	## **A gated dock needs the floor wired to its headers, not only to its mode
	## changes.** `apply_mode()` calls `_enforce_open_floor()` on every mode
	## switch, which covers arriving in a mode with everything closed; it does
	## not cover the user closing the one open header *while already there*.
	## `DccWidgets._toggle_category()` has no floor of its own — re-clicking the
	## open header always leaves the whole group closed — and in WORLD ▸ Sculpt
	## that group is one category, so the dock becomes a single heading with
	## nothing under it. CIVIL has had a floor since §6 asked for one and wires
	## it itself (`_lm_enforce_floor()`); this is the same wiring for the domains
	## the §3 gate reaches.
	##
	## Scoped to gating domains rather than applied to all three, because a
	## floor is a behaviour change to a dock that does not need one: CARTO has
	## ten headers and closing them all is a legible state there, not an empty
	## dock. `domain_gates()` is asked rather than `"world"` written down, so a
	## domain that later gains a gate gains the floor with it.
	##
	## **This is the necessary half, not the whole condition.** `domain_gates()`
	## is true of a *domain* that gates in **some** mode; the floor is only owed
	## in the mode that actually needs one. WORLD ▸ PIPELINE satisfies this
	## connect and must not floor, and until 2026-09-05 it did -- closing the
	## one open header of nine re-opened it. `_enforce_open_floor()` asks
	## `_floor_applies()` first, which is where the per-mode half lives --
	## **and since Ruling L, 2026-09-21, `WorldWorkspace` overrides that method**
	## rather than letting the base infer it: PIPELINE now carries a `shows`
	## list of its own, so *"does this mode gate"* no longer separates WORLD's
	## two halves and the base predicate alone would restore the 2026-09-05
	## defect. See `WorldWorkspace._floor_applies()` for the whole reasoning; this
	## line stays as the cheap filter that keeps CARTO from connecting ten
	## signals it can never use. CIVIL does not connect here either: it wires the
	## same handler itself through `_lm_enforce_floor()`, and reaches the floor
	## by naming a `floor_category()` rather than by gating.
	if not domain_id.is_empty() and DccShell.domain_gates(domain_id):
		for e: Dictionary in categories:
			var cat_btn: Button = e.get("button")
			if cat_btn != null and is_instance_valid(cat_btn):
				cat_btn.pressed.connect(_enforce_open_floor)

## MS-1 S4.4 (`S4_INVENTORY.md` section 17): the settings a user has put on this workspace's tools, held in
## fields that a class swap would lose because the workspace is rebuilt with the composition. A subclass names the
## fields in `tool_state_keys()`; the app reads them with `export_tool_state()` just before the unmount and hands
## them to the NEW workspace with `import_tool_state()` BEFORE its `setup()`, so the build draws its sliders and
## choices from the carried values instead of the defaults. Values only (numbers, strings, flags, small
## dictionaries): never a node, a callable or an engine handle, and never anything a survivor already holds (the
## engine mirrors the paint brush, so the engine's copy survives on its own).
var _tool_state_in: Dictionary = {}

## The names of this workspace's fields that `export_tool_state()` carries. The base carries none.
func tool_state_keys() -> Array:
	return []

## A deep copy of each field named by `tool_state_keys()`, keyed by field name. Reads only.
func export_tool_state() -> Dictionary:
	var out := {}
	for k in tool_state_keys():
		var v = get(String(k))
		out[String(k)] = v.duplicate(true) if (v is Dictionary or v is Array) else v
	return out

## Puts a carried bag into the fields, and keeps it in `_tool_state_in` for a part that is built later than this
## workspace's own fields (the Cartography workspace's colour-paint tool). Call before `setup()`. A key the bag
## does not hold, or a field this class does not name, is left alone.
func import_tool_state(bag: Dictionary) -> void:
	_tool_state_in = bag.duplicate(true)
	for k in tool_state_keys():
		if bag.has(String(k)):
			var v = bag[String(k)]
			set(String(k), v.duplicate(true) if (v is Dictionary or v is Array) else v)

## Subclass hook: add this domain's categories. The base does nothing.
func _build() -> void:
	pass

## Open the L2 category called `title`, closing its siblings the way a real
## click on its header would. Returns false when this workspace has no such
## category, which is the caller's cue that a cross-domain pointer has gone
## stale -- the whole point of routing these through one lookup.
##
## Every "→ Civilization ▸ Territories"-style button in the shell used to do
## half of this: switch domain and stop, leaving the user on a rail of
## collapsed categories with no indication which one was meant. Survivable when
## CIVIL had six; v3 gave it fourteen and CARTO ten, and an accordion opens one
## at a time, so the odds of landing on the right one by guessing went from
## poor to negligible.
## **A gated category is opened by first un-gating it** (`04-left-dock.md` §3;
## `DccShell.RAIL_NODES`' `shows`). `world/b` renders `Terrain` and hides the
## other eight, so a caller that jumps straight to `→ World ▸ Climate` while
## Sculpt is up would otherwise get `true` back, a body marked visible, and a
## wrap still hidden above it -- navigation that reports success and moves
## nothing, which is the exact failure this shell has already shipped once from
## the other end (a rail node that selected a mode and opened nothing).
##
## The mode is written through `DccShell.apply_domain_mode()`, which repaints the
## rail and re-runs the gate but does **not** call back into here -- so this
## cannot recurse, and `select_domain_mode()` (which does call here, after
## writing the mode itself) finds the wrap already visible and takes the plain
## path. Guarded on `app`, since `_railfold_probe.gd` and friends construct
## workspaces before `setup()`.
func open_category(title: String) -> bool:
	for e in categories:
		if String(e["title"]) == title:
			var wrap := _category_wrap(e)
			if wrap != null and not wrap.visible and app != null \
					and app.has_method("apply_domain_mode"):
				var m := DccShell.mode_for_category(domain_id, title)
				if not m.is_empty():
					app.call("apply_domain_mode", domain_id, m)
			if not (e["body"] as Control).visible:
				(e["button"] as Button).pressed.emit()
			return true
	return false

## Write the collapsed left dock's one line (`DCC_SHELL_SPEC.md` §1: *"A
## collapsed dock keeps its primary readout visible"*).
##
## **Called on every domain switch, by `DccApp._on_workspace_changed()`, for
## whichever workspace is now active.** Until 2026-09-05 the only writer of
## `set_dock_readout("left", …)` anywhere in the shell was
## `WorldWorkspace.push_dock_readout()`, so collapsing the dock in CIVIL or
## CARTO showed whatever WORLD had last written -- `resolved`, over a dock with
## no pipeline in it. `world_workspace.gd` overrides this with its stage state;
## the two domains that have no number of their own take the default below.
##
## The default is the domain's own rail word -- `WORLD` / `CIVIL` / `CARTO`,
## `DccShell.DOMAINS`' `rail` column -- which is the vocabulary
## `_refresh_viewport_context()` already names a domain with, and it is read
## from that table rather than restated so a rename cannot leave two spellings.
##
## **Stated rather than implied: the design does not settle this string.**
## `04-left-dock.md` §9.1 lists `ldCollapsedLabel` among the bindings lost to
## the prototype's truncation -- *"Unknown; may or may not vary by domain"* --
## so the rail word is a decision taken here, not a quotation. What the design
## does settle is that the strip is not blank and belongs to the dock beside it.
func push_dock_readout() -> void:
	if app == null:
		return
	var id := app.active_domain()
	for d in DccShell.DOMAINS:
		if String(d["id"]) == id:
			app.set_dock_readout("left", String(d["rail"]))
			return

# -- IA-2: the dock's commands in the command index ----------------------------
#
# Ruling IK, `MENU_REORGANISATION_PROPOSAL.md` 6.4 and audit G-7: a dock-only action had no row in the command index,
# so search, the quick bar and the assistant could not reach it ("New seed", "Generate roads" and "Settlement types"
# searched to "No matches"). Each command keeps its dock button and gains a row. The rows are READ off the built dock,
# not listed a second time: a call site marks its control with `DccWidgets.as_command()` and this walk finds it, so a
# command is in the index exactly while its button is in the dock.

## This workspace's dock commands, one Dictionary per command, in dock build order. A marked control gives
## `{slug, title, why_not, button}`; a subclass adds declared rows for a command whose only control lives outside the
## dock (the WORLD mode switch, the Generation rules window), each `{slug, title, why_not, call}` where `call` is the
## very Callable that control runs. The walk includes the workspaces composed into this one (CIVIL holds
## Infrastructure, CARTO holds Render), because their panels are children of this one. A control queued for deletion
## (a section being rebuilt) is skipped, and a slug is listed once: a control rebuilt under the same slug (Run
## diffusion's three labels) is the same command. Never presses anything.
func command_rows() -> Array:
	var out: Array = []
	_collect_commands(self, out, {})
	return out

## Walks the node tree under `n` and collects, once per slug, every live button that carries command metadata, as a row
## with its button. A button queued for deletion is skipped, so the command index never offers a control that is about to
## vanish.
func _collect_commands(n: Node, out: Array, seen: Dictionary) -> void:
	if n is BaseButton and n.has_meta(DccWidgets.COMMAND_META) and not n.is_queued_for_deletion():
		var m: Dictionary = n.get_meta(DccWidgets.COMMAND_META)
		if not seen.has(m["slug"]):
			seen[m["slug"]] = true
			var row := m.duplicate()
			row["button"] = n
			out.append(row)
	for c in n.get_children():
		_collect_commands(c, out, seen)

## The title of the category whose body holds `control`, or "" when none does (a control outside the accordion).
## Read by `DccShell.reveal_dock_control()` so a search press on a choice can open the category it sits in.
func category_of(control: Node) -> String:
	for e: Dictionary in categories:
		var body: Control = e.get("body")
		if body != null and is_instance_valid(body) and (body == control or body.is_ancestor_of(control)):
			return String(e.get("title", ""))
	return ""
