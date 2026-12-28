extends RefCounted
class_name DccWidgets

## `style_popup` re-applies Preferences > Text size after its own font writes (see `DccTextSize`).
const _TextSize := preload("res://shell/dcc_text_size.gd")

## The disclosure grammar (`UI_SHELL_DESIGN.md`) and the row vocabulary every
## dock is built from.
##
## Five levels, no deeper:
##
## | L1 | domain            | owns a workspace, never a mode |
## | L2 | ▾ category        | one open at a time, state persists per domain |
## | L3 | § section         | always expanded, a titled band of rows |
## | L4 | › group           | one pass or one tool; its action button sits inside |
## | L5 | + advanced        | expert dials, closed by default, defaults correct |
##
## A sixth level means the L2 category is wrong and should be split. A group
## gated by a checkbox renders at L4 and is **hidden, not disabled**, when off.
## These functions are the only sanctioned way to draw those levels, so the
## rule is enforced by there being nothing deeper to call.

# -- Row order ----------------------------------------------------------------

## A new array of `rows`, largest `key.call(row)` first; rows with equal keys keep the order they came in, which is
## the engine's own row index. Every "by population" list goes through this (Ruling LC item 7, FX-03): `sort_custom`
## is not stable, so a comparator on population alone let equal places swap when anything else in the list changed.
## `key` may return a number, or an `Array` compared element by element for a second key. `rows` itself is not touched.
## Must stay a STRICT order (never `>=`): the engine's introsort reads out of order, or errors, on a comparator that
## calls two rows each before the other.
static func largest_first(rows: Array, key: Callable) -> Array:
	var keyed: Array = []
	for i in rows.size():
		keyed.append([key.call(rows[i]), i, rows[i]])
	keyed.sort_custom(func(a: Array, b: Array) -> bool: return a[0] > b[0] if a[0] != b[0] else a[1] < b[1])
	return keyed.map(func(k: Array) -> Variant: return k[2])


# -- Menu walk ----------------------------------------------------------------

## The one recursive walk over a live menu (Ruling LC item 18, S-03): calls `visit(popup, i)` for EVERY item of `popup`,
## separators and blank rows included, in menu order, then goes into the item's submenu when it has one. Which rows a
## surface lists is its visitor's business (`CommandIndex._index_item`, `ShortcutsDialog._list_item`); the descent is not,
## so no surface can lose the commands of a submenu by the order of its own tests. A visitor that returns `true` stops the
## descent into that item's submenu; returning nothing goes on. `enter(popup)`, when given, runs once per popup before its
## items are counted. Must never emit `about_to_popup` itself: some of those handlers act (`command_index.gd`'s header).
## The phone's MENU (`phone_menu.gd`) is not a caller: it draws one popup per page and never recurses.
static func walk_menu(popup: PopupMenu, visit: Callable, enter := Callable()) -> void:
	if enter.is_valid():
		enter.call(popup)
	for i in popup.item_count:
		var stop: Variant = visit.call(popup, i)
		var sub := popup.get_item_submenu(i)
		if stop == true or sub == "":
			continue
		var node := popup.get_node_or_null(NodePath(sub))
		if node is PopupMenu:
			walk_menu(node as PopupMenu, visit, enter)


# -- L2 category --------------------------------------------------------------

## A collapsible category. Returns the body VBox (the caller fills it). There is
## no `header_extra` parameter (an earlier version of this comment named one);
## on the phone only, a control-count label is added right of the header.
## Categories are accordion siblings --
## `group` ties them together so opening one closes the rest.
static func category(parent: Control, title: String, group: Array,
		open: bool = false) -> VBoxContainer:
	var wrap := VBoxContainer.new()
	wrap.add_theme_constant_override("separation", 0)
	wrap.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	parent.add_child(wrap)

	var btn := Button.new()
	## `false`, not the `true` this carried before: "normal"/"pressed" below
	## are `inset()` (a real `StyleBoxEmpty`, margin only, so `flat` costs it
	## nothing) but "hover" is a genuine `line_soft` wash, and a flat `Button`
	## draws no stylebox in any state -- so every L2 category header in every
	## dock had no hover feedback at all. `layers_popover.gd`'s own finding,
	## reproduced independently on an isolated probe before this changed.
	btn.flat = false
	btn.focus_mode = Control.FOCUS_NONE
	btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
	## A category header is itself a dock row (an L2 disclosure header), so it
	## takes the same `row_min_h`/`fs_readout` pair `_row()` takes for its own
	## label -- `fs_readout` rather than `fs_prose` because this label is set in
	## Plex (`mono(1)` two lines down), matching §57's "sans and mono take
	## different multipliers off the same rung" finding.
	var cat_tablet := DccTheme.is_tablet()
	btn.custom_minimum_size.y = DccTheme.role_px("row_min_h") if cat_tablet else 30
	btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	btn.add_theme_font_size_override("font_size",
		DccTheme.role_px("fs_readout") if cat_tablet else DccTheme.FS_SMALL)
	btn.add_theme_font_override("font", DccTheme.mono(1))
	btn.add_theme_color_override("font_color", DccTheme.c("text_bright"))
	btn.add_theme_stylebox_override("normal", DccTheme.inset(12, 0, 12, 0))
	btn.add_theme_stylebox_override("hover", DccTheme.flat(DccTheme.c("line_soft")))
	btn.add_theme_stylebox_override("pressed", DccTheme.inset(12, 0, 12, 0))

	## **Phone only: the per-row control count.**
	## `design/Cartalith Android Phone.dc.html`'s `02 Domain` screen puts a
	## `10px 'IBM Plex Mono';color:#6f7478` number at the end of every category
	## row -- "the count is the number of controls inside, so depth is legible
	## before the tap" -- and no desktop or tablet artboard draws one, so the
	## header stays a bare `Button` everywhere else and this costs those two
	## compositions exactly one `size_flags` assignment.
	var head: Control = btn
	var count_label: Label = null
	if DccTheme.is_phone():
		var hbox := HBoxContainer.new()
		hbox.add_theme_constant_override("separation", 4)
		hbox.add_child(btn)
		count_label = DccTheme.mono_label("", "text_faint", DccTheme.FS_TINY, 0)
		count_label.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		var cpad := MarginContainer.new()
		cpad.add_theme_constant_override("margin_right", 12)
		cpad.add_child(count_label)
		hbox.add_child(cpad)
		head = hbox
	wrap.add_child(head)

	var body := VBoxContainer.new()
	body.add_theme_constant_override("separation", 0)
	body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	body.visible = open
	wrap.add_child(body)
	wrap.add_child(DccTheme.rule())

	var entry := {"button": btn, "body": body, "title": title}
	group.append(entry)
	btn.text = "%s  %s" % [DccIcons.SYMBOLS["caret"] if open else DccIcons.SYMBOLS["submenu"], title]
	btn.pressed.connect(func(): _toggle_category(entry, group))
	## Deferred because the body is empty right now: the caller fills it with the
	## VBox this returns, synchronously, in the same call stack. `call_deferred`
	## runs at the end of the frame's idle pass, by which time it is populated --
	## and it works on a node that is not yet in the tree, which matters because a
	## workspace builds its whole panel before `register_workspace()` attaches it.
	if count_label != null:
		_fill_category_count.bind(body, count_label).call_deferred()
	return body

## Meta keys for `fill_when_visible`: the pending fill, and whether the body's
## `visibility_changed` is already wired to flush it. Meta rather than a
## dictionary on a helper object so the state dies with the body -- a freed
## body takes its pending fill with it, and nothing here keeps it alive.
const _LAZY_FILL_META := &"dcc_lazy_fill"
## See the comment above: set once the body's `visibility_changed` is wired.
const _LAZY_WIRED_META := &"dcc_lazy_wired"

## Run `fill` now if `body` is on screen, otherwise remember it and run it the
## moment `body` becomes visible.
##
## Why: a CIVIL or WORLD dock category that is collapsed draws nothing, yet its
## refill used to run in full on every `generation_finished`, and three of them
## (Economy's By-faction readout, Military, Relationships) and WORLD's Ecology
## each make one O(grid) Rust call -- about 190-230 ms apiece at 2048 wide and
## ~800-950 ms at 4096 (`OUTSTANDING_WORK.md` "Every generate freezes the main
## thread"). Nothing sees the result until the category is opened, so the work
## waits for that.
##
## Contract, which callers rely on:
## - `fill` must be self-contained -- it clears the body's old children itself
##   and then fills. Nothing is cleared here, so while a fill is pending the
##   stale children stay put (hidden, never drawn: the flush runs inside the
##   same `visible = true` that would have drawn them) and every node a caller
##   kept a reference into (e.g. a section handle) is still valid.
## - Calling again before the flush replaces the pending fill; only the latest
##   runs, once. A fill that runs directly (visible body) discards any pending
##   one, so a stale fill can never run after a fresher one.
## - A body outside the tree cannot receive `visibility_changed` reliably, so it
##   fills at once rather than risk never filling.
## - Output is identical to an eager fill: `fill` reads the engine when it runs,
##   which is the same data the eager fill would have read, because every path
##   that changes it also calls this again.
static func fill_when_visible(body: Control, fill: Callable) -> void:
	if not is_instance_valid(body):
		return
	if body.is_visible_in_tree() or not body.is_inside_tree():
		## Direct fill supersedes whatever was pending.
		if body.has_meta(_LAZY_FILL_META):
			body.remove_meta(_LAZY_FILL_META)
		fill.call()
		return
	body.set_meta(_LAZY_FILL_META, fill)
	if not body.has_meta(_LAZY_WIRED_META):
		body.set_meta(_LAZY_WIRED_META, true)
		body.visibility_changed.connect(_on_lazy_body_visibility.bind(body))

## True while `body` holds a fill that has not run yet. A caller that would
## refill the body by another path (a cursor step, say) skips when this is true,
## because the pending fill reads the same live state when it finally runs.
static func has_pending_fill(body: Control) -> bool:
	return is_instance_valid(body) and body.has_meta(_LAZY_FILL_META)

## Run `body`'s pending fill now, if it has one, whether or not it is visible.
## For a test that reads a body's text without opening its category; the shell
## itself only flushes through the visibility signal.
static func flush_pending_fill(body: Control) -> void:
	if not is_instance_valid(body) or not body.has_meta(_LAZY_FILL_META):
		return
	var fill: Callable = body.get_meta(_LAZY_FILL_META)
	## Removed before the call: the fill itself may re-enter `fill_when_visible`
	## (a refill that triggers a rebuild) and must not find itself still pending.
	body.remove_meta(_LAZY_FILL_META)
	if fill.is_valid():
		fill.call()

## `visibility_changed` fires on show and on hide; only the show flushes.
static func _on_lazy_body_visibility(body: Control) -> void:
	if is_instance_valid(body) and body.is_visible_in_tree():
		flush_pending_fill(body)

## How many controls a category holds, for the phone drill row's count column.
##
## Counts *controls*, not nodes: a `SpinBox` and an `OptionButton` are each one
## control made of several `BaseButton`s and a `LineEdit`, so the walk counts
## them and stops rather than descending. Everything else that a finger can move
## -- a slider, a checkbox, an action, a text field -- counts once.
static func _fill_category_count(body: Node, label: Label) -> void:
	if not is_instance_valid(body) or not is_instance_valid(label):
		return
	var n := _count_controls(body)
	label.text = "%d" % n if n > 0 else ""

## On a control that is there only now and then, so that a category's count does not promise it (FX-08b's Waiting list).
const UNCOUNTED_META := "dcc_uncounted"

## Recursive control counter behind [`_fill_category_count`]: `SpinBox` and
## `OptionButton` count once and are not descended (their internals are several
## controls), buttons/ranges/line and text edits count once, containers recurse.
static func _count_controls(node: Node) -> int:
	var n := 0
	for child in node.get_children():
		if child.has_meta(UNCOUNTED_META):
			continue
		if child is SpinBox or child is OptionButton:
			n += 1
			continue
		if child is BaseButton or child is Range or child is LineEdit or child is TextEdit:
			n += 1
			continue
		n += _count_controls(child)
	return n

## Accordion step: opens `entry`'s body if it was closed and closes every
## sibling in `group`; clicking the open one closes it (so zero may be open).
## Also swaps the caret glyph and header colour, which must stay in step with
## the initial state [`category`] writes.
static func _toggle_category(entry: Dictionary, group: Array) -> void:
	var opening: bool = not (entry["body"] as Control).visible
	for e in group:
		var on: bool = e == entry and opening
		(e["body"] as Control).visible = on
		var b: Button = e["button"]
		b.text = "%s  %s" % [
			DccIcons.SYMBOLS["caret"] if on else DccIcons.SYMBOLS["submenu"], e["title"]]
		b.add_theme_color_override("font_color",
			DccTheme.c("accent") if on else DccTheme.c("text_bright"))

## A numbered, stateful L2 category -- the Generation Pipeline's own stage row
## (`DCC_SHELL_SPEC.md` §5.1: "number, state dot, name, state label,
## disclosure chevron").
##
## **No current caller** (2026-08-24): v3 replaced WORLD's numbered ten-stage
## list with nine subject categories, and the stages became L3 sections inside
## them (`world_workspace.gd`'s `CATEGORIES`). Kept rather than deleted because
## it is the only row type that can carry a marker changing *after* the row is
## built, which is a real capability and not a v3-specific one -- and because
## deleting it would take §5.1's reasoning below with it. If nothing has
## claimed it by the time WORLD is next reworked, delete it then.
##
## `category()`'s single-string title can't host a state
## marker that changes after the row is built -- a bridge signal can flip a
## stage stale once the dock already exists -- so this is a genuine second row
## type, not `category()` restyled. The accordion contract (one open at a
## time, sharing `group` with any other `category()`/`stage_category()` calls
## on the same panel) is identical, which is why it reuses `_toggle_category`
## rather than a parallel implementation.
## Returns `{"body": VBoxContainer, "state_label": Label}` -- the caller owns
## updating `state_label.text` / its font colour as the world's state changes.
static func stage_category(parent: Control, number: String, title: String,
		group: Array, open: bool = false) -> Dictionary:
	var wrap := VBoxContainer.new()
	wrap.add_theme_constant_override("separation", 0)
	wrap.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	parent.add_child(wrap)

	var head := HBoxContainer.new()
	head.add_theme_constant_override("separation", 4)
	wrap.add_child(head)

	var btn := Button.new()
	## See `category()`'s own comment: not flat, for the same reason -- its
	## "hover" override is a real fill this shared shape needs drawn.
	btn.flat = false
	btn.focus_mode = Control.FOCUS_NONE
	btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
	btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	## See `category()`'s own comment -- same row, same role pair.
	var stage_tablet := DccTheme.is_tablet()
	btn.custom_minimum_size.y = DccTheme.role_px("row_min_h") if stage_tablet else 30
	btn.add_theme_font_size_override("font_size",
		DccTheme.role_px("fs_readout") if stage_tablet else DccTheme.FS_SMALL)
	btn.add_theme_font_override("font", DccTheme.mono(1))
	btn.add_theme_color_override("font_color", DccTheme.c("text_bright"))
	btn.add_theme_stylebox_override("normal", DccTheme.inset(12, 0, 0, 0))
	btn.add_theme_stylebox_override("hover", DccTheme.flat(DccTheme.c("line_soft")))
	btn.add_theme_stylebox_override("pressed", DccTheme.inset(12, 0, 0, 0))
	head.add_child(btn)

	var state_label := DccTheme.mono_label("", "text_dim", DccTheme.FS_MICRO, 1)
	var state_pad := MarginContainer.new()
	state_pad.add_theme_constant_override("margin_right", 12)
	state_pad.add_child(state_label)
	head.add_child(state_pad)

	var body := VBoxContainer.new()
	body.add_theme_constant_override("separation", 0)
	body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	body.visible = open
	wrap.add_child(body)
	wrap.add_child(DccTheme.rule())

	var entry := {"button": btn, "body": body, "title": "%s  %s" % [number, title]}
	group.append(entry)
	btn.text = "%s  %s  %s" % [
		DccIcons.SYMBOLS["caret"] if open else DccIcons.SYMBOLS["submenu"], number, title]
	btn.pressed.connect(func(): _toggle_category(entry, group))
	return {"body": body, "state_label": state_label}

# -- L3 section ---------------------------------------------------------------

## A titled band of rows, always expanded. Returns the body VBox.
##
## `elide: true` on the `header()` call, lane GRID 2026-09-13: safe here and
## only here among that function's callers, because `head` below is the SOLE
## child of `pad`, a `MarginContainer` that sizes an only child to its own
## full inner rect regardless of the child's minimum -- unlike
## `left_dock_title`/`right_dock_title` (`dcc_shell.gd`), which sit beside a
## `SIZE_EXPAND_FILL` spacer and collapsed to 1 px when a first cut of this
## made `header()` clip unconditionally. See `DccTheme.header()`'s own doc for
## why the choice moved to the caller.
static func section(parent: Control, title: String) -> VBoxContainer:
	var head := DccTheme.header(title, "§", true)
	var pad := MarginContainer.new()
	pad.add_theme_constant_override("margin_left", 14)
	pad.add_theme_constant_override("margin_top", 10)
	pad.add_theme_constant_override("margin_bottom", 4)
	pad.add_child(head)
	parent.add_child(pad)

	var body := VBoxContainer.new()
	body.add_theme_constant_override("separation", 2)
	body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var bpad := MarginContainer.new()
	bpad.add_theme_constant_override("margin_left", 14)
	bpad.add_theme_constant_override("margin_right", 12)
	bpad.add_theme_constant_override("margin_bottom", 6)
	bpad.add_child(body)
	parent.add_child(bpad)
	return body

# -- L4 group -----------------------------------------------------------------

## One pass or one tool. Its action button belongs inside the returned body,
## never in the section around it.
static func group(parent: Control, title: String, open: bool = true,
		sigil: String = "") -> VBoxContainer:
	var mark: String = sigil if sigil != "" else DccIcons.SYMBOLS["expand"]
	var btn := Button.new()
	btn.flat = true
	btn.focus_mode = Control.FOCUS_NONE
	btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
	## DS-03's reflow, extended to the L4 header. A `Button`'s minimum width is
	## the width of its whole label, and this header had neither autowrap nor a
	## parent guard while `action()` -- the sibling factory ten screens down --
	## carried both. That asymmetry was not a decision; nothing above this line
	## ever said anything about width.
	##
	## **Measured before it was changed** (`_grphdr_probe.gd`, `_grpfloor_probe.gd`;
	## seeds 483920 / 77021 / 4242, which agreed on every figure below; laptop
	## density, left dock 330 / right dock 280). 79 `group()` call sites plus the
	## four `advanced()` ones. **141 surface states per seed** -- ten rail nodes,
	## every L2 category inside each, and every arm of
	## `RightDock._tool_section()` in the domain that arm requires. In 69 of
	## those 141 a dock could not be dragged down to its documented floor, and a
	## group header was the node holding it open in **6 of the 69** -- two
	## distinct headers, each appearing in several rail-node contexts:
	##
	##   CIVIL ▸ Military   `› WHO THE BANDS ARE MEASURED AGAINST` (265 px)
	##                      floor 300, drag stopped at 306
	##   RIGHT ▸ Journey    `› VESSEL REFERENCE · SPEED BY WATER` (258 px)
	##                      floor 260, drag stopped at 273
	##
	## Two headers is a thin case for re-basing a widget with 83 call sites, so
	## the cost was measured rather than argued (`_grpwrap_shot.gd`, **windowed**
	## 1600x1000, light palette, four surfaces): at the shipped dock widths the
	## change moves **0 pixels of 1 600 000**, against a positive control -- one
	## group toggled -- of 37 428. Re-run at the desktop pair (372/304) and at
	## tablet (`--force-touch`, 400/400, where the header takes the 11 px
	## `fs_dock_header` instead of `FS_HEADER`): 0 there too.
	##
	## It is free because a wrapped `Button` in a column still DRAWS at the full
	## dock width -- autowrap only lowers its minimum, and it lowers it to **0**,
	## not to the widest word. `_grpguard_probe.gd` asserts both halves of that
	## on the live header, because a ~0 minimum is one step from `MISTAKES.md`'s
	## `clip_text` trap: measured `min.x = 0.0` while `size.x = 265` in its own
	## column, text intact and `clip_text` false.
	##
	## Afterwards the full 141-state sweep re-runs with **0 regressions**: 135
	## states unchanged, 6 improved, and no group header binds any dock above
	## its floor. The remaining 65 states that still cannot reach their floor
	## are held open by `Label`s (41), `OptionButton`s (10), `RichTextLabel`s
	## (8), `HSlider` rows (5) and one `TextureRect` -- none of which this
	## change touches. CIVIL ▸ Landmarks still stops at 328, CARTO ▸ Layers &
	## style at 333. **The dock floors are aspirational for reasons this change
	## does not address**; it removes group headers as one of the causes.
	##
	## The guard is `action()`'s, and its question is **"does a sibling compete
	## for my width"**, not "which class is my parent" -- a `GridContainer`
	## shares width across columns exactly as an `HBoxContainer` shares it
	## across children, and it was the arm a verifier had to add to `action()`.
	## No group header live in the shell sits in a width-distributing parent
	## today: 0 of 75 / 92 / 90 headers (one figure per seed) across 16 surface
	## states each, asserted over the whole `app` subtree by
	## `_grpguard_probe.gd` rather than inferred from the call sites. The guard
	## is here anyway because `action()`'s own note records `set_tool_options()`
	## handing that factory an `HBoxContainer` and costing 225 px of map.
	var grp_shares_width := (parent is BoxContainer and not (parent as BoxContainer).vertical) \
		or parent is HFlowContainer \
		or parent is GridContainer
	if not grp_shares_width:
		btn.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	## An L4 group header is a dock row too (§57's "row_min_h" -- "Dock list
	## rows and menu items"); its own type is `FS_HEADER` (9), which is exactly
	## `ROLE`'s `fs_dock_header` desktop figure (`[9, 11]`), not `fs_readout`.
	##
	## `custom_minimum_size.y` stays a FLOOR, not a fixed height: with autowrap
	## above it, a header that wraps to two lines in a narrowed dock reports a
	## content minimum taller than this and grows. That is the intent -- the
	## owner's DS-03 ruling is "keep everything, reflow only", so a header that
	## no longer fits gets a second line rather than an ellipsis that would
	## delete half of what it names.
	var grp_tablet := DccTheme.is_tablet()
	btn.custom_minimum_size.y = DccTheme.role_px("row_min_h") if grp_tablet else 22
	btn.text = "%s %s" % [mark, title.to_upper()]
	btn.add_theme_font_size_override("font_size",
		DccTheme.role_px("fs_dock_header") if grp_tablet else DccTheme.FS_HEADER)
	btn.add_theme_font_override("font", DccTheme.mono(2, true))
	btn.add_theme_color_override("font_color", DccTheme.c("text_faint"))
	btn.add_theme_stylebox_override("normal", DccTheme.empty())
	btn.add_theme_stylebox_override("hover", DccTheme.empty())
	btn.add_theme_stylebox_override("pressed", DccTheme.empty())
	parent.add_child(btn)

	var body := VBoxContainer.new()
	body.add_theme_constant_override("separation", 2)
	body.visible = open
	var pad := MarginContainer.new()
	pad.add_theme_constant_override("margin_left", 10)
	pad.add_child(body)
	parent.add_child(pad)
	btn.pressed.connect(func():
		body.visible = not body.visible
		btn.text = "%s %s" % [mark, title.to_upper()])
	return body

# -- L5 advanced --------------------------------------------------------------

## Expert dials, closed by default. If a value in here has to be changed for a
## normal result, the default above it is wrong -- fix the default instead.
static func advanced(parent: Control, title: String = "advanced") -> VBoxContainer:
	return group(parent, title, false, "+")

# -- Rows ---------------------------------------------------------------------

## Width in px of the label column of a settings row; `_row` applies it and other windows (for
## example the faction roster's colour and religion rows) reuse it so their labels line up. No source
## found for the 132 at this line.
const ROW_LABEL_W := 132
## The least a slider's name keeps in a column (`slider()`), where it otherwise takes all the slack. The widest column
## rows left 122 to 126 units for it (CARTO ▸ Icons and Colours, 2026-12-27); 96 is a judgement with room under that.
const ROW_LABEL_MIN := 96
## Whether the tile bake and the controls round it are offered: WORLD ▸ Generate ▸ Finalize, and Preferences ▸ Tiles & LOD ▸
## Tile size · LOD levels and Atlas cache. Off (owner, Ruling LC item 42, 2026-12-22): the map does not read baked tiles, so
## a bake only locked the world. The code stays for the reader (OUTSTANDING R7). A world that IS finalized always keeps its
## Un-finalize button, whatever this says. A `static var`, not a const, so the bake probes can turn it on before they boot.
static var bake_offered := false
## `width:44px;text-align:right` on the canvas's value column. 56 was 27 % wide
## and stole the slack the label needed.
const ROW_VALUE_W := 44
## `width:78px;height:2px` -- the canvas's parameter track, fixed for every row
## in every dock. The tool options bar draws the same control at 70 px; 78 is
## the dock figure and this constant only serves dock rows.
const TRACK_W := 78


## §11: "no fills on panels; regions are separated by hairlines only. Radius 0
## everywhere." A slider follows the same rule -- a 2 px rule, the travelled
## part in accent, and **no grabber**. Godot's default is a thick track with a
## round knob, which reads as a web form rather than a tool.
##
## `StyleBoxFlat.content_margin_*` is how thin the drawn bar reads: with no
## `custom_minimum_size` of its own, a StyleBox's minimum size *is* its content
## margins, and Godot centres that minimum inside the control's real height --
## so `top=1,bottom=1` here draws a 2 px line centred in the 14 px control, not
## a 14 px slab. `role_px("slider_track_h")` (`[2, 3]`, §57's own measured
## pair) is that same total split as evenly as an odd tablet figure allows.
static func _style_slider(s: HSlider) -> void:
	var thickness := DccTheme.role_px("slider_track_h") if DccTheme.is_tablet() else 2
	var track := StyleBoxFlat.new()
	track.bg_color = DccTheme.c("line")
	track.content_margin_top = thickness / 2
	track.content_margin_bottom = thickness - thickness / 2
	s.add_theme_stylebox_override("slider", track)
	var filled := StyleBoxFlat.new()
	filled.bg_color = DccTheme.c("accent")
	s.add_theme_stylebox_override("grabber_area", filled)
	s.add_theme_stylebox_override("grabber_area_highlight", filled)
	## An empty texture is how a grabber is removed; setting a size of zero
	## still draws the theme default.
	s.add_theme_icon_override("grabber", ImageTexture.new())
	s.add_theme_icon_override("grabber_highlight", ImageTexture.new())
	s.add_theme_icon_override("grabber_disabled", ImageTexture.new())
	s.add_theme_constant_override("center_grabber", 1)

## `GUI_GAP_REGISTER.md` §57 / `UNWIRED_FUNCTIONS.md` "the tablet interior
## walk": resolved here, at the one place every dock parameter row passes
## through, rather than by a class-dispatched walk over the finished tree --
## §57's refutation #2 is exactly that a walk cannot tell this row apart from
## any other `HBoxContainer` once built, but this factory always knows it is
## building a dock row. `role_px("row_min_h")` is `ROLE`'s own "Dock list rows
## and menu items" pair (`[0, 44]` -- the desktop `0` means "no constraint",
## not "floor to zero", so the literal `24` stays the desktop figure and only
## tablet reads the table) and `"fs_prose"` is the row label's own pair
## (`[11, 14]`, matching the `FS_SMALL` this replaced on tablet only).
static func _row(parent: Control, label_text: String, tooltip: String) -> HBoxContainer:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	row.custom_minimum_size.y = DccTheme.role_px("row_min_h") if DccTheme.is_tablet() else 24
	row.tooltip_text = tooltip
	## `font-family:'Helvetica Neue';font-size:11px;color:#a9adb0` on every
	## parameter row in the canvas's left dock -- prose, not Plex, and one ink
	## step brighter than `text_dim`. Only the *value* on the right is Plex.
	## This row is the single most repeated thing in the shell, so drawing its
	## label in mono put a monospaced texture across every dock in the app that
	## the reference does not have anywhere.
	var label_fs := DccTheme.role_px("fs_prose") if DccTheme.is_tablet() else DccTheme.FS_SMALL
	var l := DccTheme.label(label_text, "text_secondary", label_fs)
	l.custom_minimum_size.x = ROW_LABEL_W
	l.clip_text = true
	## GUI_GAP_REGISTER.md phone residue: "World data ▸ Economy rows end
	## `…silver, clay, buildst` -- a hard cut at the panel edge with no
	## affordance." This is that row's own builder -- the single most
	## repeated thing in the shell, per this function's own header, so every
	## caller inherits the fix from here rather than each patching its own
	## copy. `dcc_shell.gd::phone_fit()`'s generalised Label pass does not
	## reach this one: it only trims a `Label` sized by `SIZE_EXPAND`, and
	## this one is sized by the fixed `ROW_LABEL_W` above instead -- the same
	## shape `right_dock.gd` and this file's own `_project_picker` header
	## already fix with this exact pair of properties.
	l.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	row.add_child(l)
	parent.add_child(row)
	return row

## One fine-adjust button of a phone slider row: `dir` is -1 or +1 steps of the
## slider's own `step`, `PHONE_TAP_MIN` (44) x `unit` square. Must never move the
## value past min/max (`Range` clamps) or skip `on_release`, which is where undo
## snapshots live. `unit` < 0 (no unit given) means `phone_scale()`, i.e. real
## pixels, right only where nothing else scales the row; `slider()` passes 1.0
## (see the note there). See `phone_step_buttons`.
static func _step_button(glyph: String, s: HSlider, dir: float, on_release: Callable, unit: float = -1.0) -> Button:
	var b := Button.new()
	b.text = glyph
	b.focus_mode = Control.FOCUS_NONE
	var k := DccTheme.phone_scale() if unit < 0.0 else unit
	b.custom_minimum_size = Vector2.ONE * float(DccTheme.PHONE_TAP_MIN) * k
	## An explicit size, so the glyph scales with the button: `phone_fit()`'s walk scales only a font OVERRIDE, and
	## with none the `-` and `+` drew at the stock 13 px inside a 115 px button on a 1080 px handset (5 units,
	## measured 2026-11-30). `FS_BODY`, the row label's own size (labelled judgement: the glyph reads as part of
	## the row, not as a heading).
	b.add_theme_font_size_override("font_size", maxi(1, roundi(DccTheme.FS_BODY * k)))
	b.set_meta("slider_step_button", true)
	b.pressed.connect(func():
		var before := s.value
		s.value = before + dir * s.step
		if s.value != before and on_release.is_valid():
			on_release.call())
	return b

## Ruling IC item 5 for a slider a caller built itself (not through `slider()`): on the phone, puts a `-`
## `_step_button` before `s` and a `+` after it, as siblings in `s`'s parent, which must be a horizontal row
## (an `HBoxContainer`) that already holds `s`. Does nothing off the phone. Must never run twice on one slider
## (it would add a second pair) or be given a slider that is not yet parented (no row to put the buttons in).
## `unit` is the buttons' scale: the shell's `phone_scale()` by default (a row nothing else scales, such as the
## phone sim strip's year scrub), `1.0` inside a window `phone_present()` content-scales or a subtree
## `DccShell.phone_fit()` walks (either already carries the phone scale, and applying it twice squares it).
static func phone_step_buttons(s: HSlider, on_release: Callable = Callable(), unit: float = -1.0) -> void:
	if not DccTheme.is_phone():
		return
	var p := s.get_parent()
	var minus := _step_button("−", s, -1.0, on_release, unit)
	p.add_child(minus)
	p.move_child(minus, s.get_index())
	var plus := _step_button("+", s, 1.0, on_release, unit)
	p.add_child(plus)
	p.move_child(plus, s.get_index() + 1)

## A continuous value: slider plus a right-aligned numeric readout. `on_change`
## is called with every value, including mid-drag -- cheap writes only, per
## `on_release`'s own doc below. Returns a Dictionary of the parts so a caller
## can refresh the row when the engine's value changes underneath it.
##
## `on_release`, if given, fires once when a drag ends (`Slider.drag_ended`):
## the `input` vs `change` split the reference's own `tparam()` uses --
## `input` (every tick) writes the value and updates the label, `change`
## (release) is where expensive work belongs. `HSlider` has no equivalent
## one-shot signal for keyboard-driven changes (arrow keys fire `value_changed`
## per press with no drag to end), so `on_release` does not fire from the
## keyboard today -- a real, minor gap against a mouse/touch drag, not solved
## here rather than papered over with a guess at "was this really a release."
static func slider(parent: Control, label_text: String, minimum: float, maximum: float,
		step: float, value: float, unit: String, on_change: Callable,
		tooltip: String = "", on_release: Callable = Callable()) -> Dictionary:
	var row := _row(parent, label_text, tooltip)
	var s := HSlider.new()
	s.min_value = minimum
	s.max_value = maximum
	s.step = step
	s.value = value
	## `width:78px;height:2px` -- a fixed track, not an expanding one. The
	## canvas gives the *label* the slack and keeps every track in a dock the
	## same length, so the five steering dials read as one column of bars. An
	## expanding track measured 128 px here at a 372 px dock and grew with the
	## dock, which is why long parameter names ("Enable continental shelves")
	## were clipping while the bar beside them had room to spare.
	s.size_flags_horizontal = Control.SIZE_SHRINK_END
	s.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	## `role_px("slider_track_w")` (`[70, 90]`) on tablet only -- `TRACK_W` (78)
	## is the dock's own desktop figure and stays put; the control's own 14 px
	## height is an interaction floor already comfortably above the 2-3 px
	## visual line `_style_slider()` draws, so it is left alone here rather than
	## resized to a figure that would make the touch target *smaller*.
	var track_w := DccTheme.role_px("slider_track_w") if DccTheme.is_tablet() else TRACK_W
	s.custom_minimum_size = Vector2(track_w, 14)
	s.focus_mode = Control.FOCUS_NONE
	_style_slider(s)
	if DccTheme.is_phone():
		## The phone's row gives the label the slack instead of a spacer, and lets it shrink (it already ellipsises):
		## with the -/+ the fixed 132-unit label made the row 344 units, wider than the landscape phone's side sheet
		## (315 units at 569 x 341 dp), so the readout and the sheet's close ran off its right edge (measured
		## 2026-11-30, `tools/phscale_audit_drive.gd`). Portrait keeps the same look: label left, controls right.
		var lbl := row.get_child(0) as Control
		lbl.custom_minimum_size.x = 0.0
		lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	else:
		var gap := DccTheme.spacer()
		row.add_child(gap)
		if parent is VBoxContainer:
			## In a column the row is as wide as the column, so the name takes the slack itself and can give some of its
			## 132 back: held at 132, a row in a nested section made the whole dock 2 to 14 units wider. A row in a bar
			## is sized by its own minimum, so there the name keeps its width. The spacer stays where it is
			## (`WorldWorkspace._wrap_slider_cell` takes it by index).
			var named := row.get_child(0) as Control
			named.custom_minimum_size.x = ROW_LABEL_MIN
			named.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			gap.size_flags_horizontal = Control.SIZE_FILL
	## Ruling IC item 5 (2026-11-28): a finger cannot land on one step of a 3 px
	## track, so the phone gets `-` and `+` either side of it. One press = one
	## `step`, through the slider's own `value` (so `on_change` and the clamp to
	## min/max run exactly as for a drag) then `on_release` as a drag's end would.
	var phone := DccTheme.is_phone()
	if phone:
		## Two 44 dp buttons cost ~100 px: a tighter row and a shorter track keep the row's minimum under a 450 px
		## phone's sheet (measured 421 px with the stock 8 px gaps and 78 px track, 2026-11-29).
		row.add_theme_constant_override("separation", 4)
		s.custom_minimum_size.x = minf(s.custom_minimum_size.x, 60.0)
	row.add_child(s)
	## `1.0`: the -/+ are authored at 44 units, like every other control in this row, and scaled ONCE by whatever
	## scales the row: `DccShell.phone_fit()`'s walk in a dock or sheet (it multiplies `custom_minimum_size` by the
	## phone unit) or a `phone_present()` window's content scale. The default (`phone_scale()`) was scaled a second
	## time by either: 44 x 2.62^2 = 302 px buttons on a 1080 px handset, every slider row wider than the screen, so
	## the Layers popover, Generation rules and the dock sheets ran off the right edge (owner, 2026-11-30: "some
	## menus don't scale properly anymore"; regression from `0cac4b6c`, measured by `tools/phscale_audit_drive.gd`).
	phone_step_buttons(s, on_release, 1.0)
	var readout_fs := DccTheme.role_px("fs_readout") if DccTheme.is_tablet() else DccTheme.FS_SMALL
	var readout := DccTheme.mono_label("", "text", readout_fs, 0)
	readout.custom_minimum_size.x = ROW_VALUE_W
	readout.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	row.add_child(readout)

	var fmt := func(v: float) -> String:
		var digits := 0 if step >= 1.0 else (1 if step >= 0.1 else 2)
		return ("%.*f%s" % [digits, v, unit])
	readout.text = fmt.call(value)
	s.value_changed.connect(func(v: float):
		readout.text = fmt.call(v)
		on_change.call(v))
	if on_release.is_valid():
		s.drag_ended.connect(func(_value_changed: bool): on_release.call())
	return {"row": row, "slider": s, "readout": readout, "format": fmt}

## The tablet's two-line slider cell for a DOCK row: the label and the readout
## on one line, the track alone on a 44 px line beneath (`Cartalith Tablet.dc.html`'s
## `st.sliders`, lines 169-174, the shape `world_workspace.gd::_wrap_slider_cell`
## already gives WORLD's rows). Why it exists: a one-line row is `ROW_LABEL_W` (132)
## + `slider_track_w` (90) + `ROW_VALUE_W` (44) + separations = 290 px before the
## dock's own margins, which is more than the 320 px landscape tablet dock
## (`DccTheme.W_DOCK_TABLET`) has, and a disabled-h-scroll dock grows to fit its
## widest row instead of clipping it (`MISTAKES.md`, the `ScrollContainer` row).
##
## **Tablet only, both orientations**: it returns `made` untouched on desktop
## and on the phone, so those shells stay byte-identical. **One-way, not a
## two-shape swap**: the stacked cell is narrower than any dock this shell has
## (232 portrait, 320 landscape), so there is no orientation that wants the wide
## shape back and nothing to reflow on rotation -- unlike WORLD's own cells,
## which keep `_mount_wide` for the 400 px dock this change retires.
##
## Reflow only (DS-03): the label, `HSlider` and readout are the exact nodes
## `slider()` built and wired -- they are *reparented*, so no signal, range,
## tooltip or `fmt` closure changes -- and `made["row"]` becomes the new
## `VBoxContainer`, which every later `modulate`/inert-dimming call accepts (each
## takes a `Control`). **Must never** be given a `made` whose row a caller has
## already added children to or typed as `HBoxContainer` (the landmark cap rows
## do both, and narrow their own track instead).
static func stack_slider_row(made: Dictionary) -> Dictionary:
	if not DccTheme.is_tablet():
		return made
	var wide: HBoxContainer = made["row"]
	var host := wide.get_parent()
	var label: Control = wide.get_child(0)
	var spacer: Control = wide.get_child(1)
	var slider: HSlider = made["slider"]
	var readout: Control = made["readout"]
	var stack := VBoxContainer.new()
	stack.add_theme_constant_override("separation", 2)
	stack.tooltip_text = wide.tooltip_text
	var line1 := HBoxContainer.new()
	line1.add_theme_constant_override("separation", 8)
	stack.add_child(line1)
	var line2 := MarginContainer.new()
	line2.custom_minimum_size.y = DccTheme.role_px("row_min_h")
	stack.add_child(line2)
	for n in [label, spacer, slider, readout]:
		wide.remove_child(n)
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	line1.add_child(label)
	## Cleared to 0 like `_mount_compact`'s readout: a long unit must not be
	## elided (a clipped number reads as a different number).
	readout.custom_minimum_size.x = 0
	line1.add_child(readout)
	slider.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	slider.custom_minimum_size.x = 0
	## Fill the 44 px line, not shrink to the slider's own 14 px: a finger's target is the slider's rect, so the line was 44 px
	## tall and the thing in it 14 (owner report 2026-11-23, label forms on touch; the 44 dp floor).
	slider.size_flags_vertical = Control.SIZE_FILL
	line2.add_child(slider)
	spacer.queue_free()
	var idx := wide.get_index()
	host.add_child(stack)
	host.move_child(stack, idx)
	host.remove_child(wide)
	wide.queue_free()
	made["row"] = stack
	return made

## `slider()` followed by `stack_slider_row()`: the call for a parameter row in a
## docked panel (CIVIL and CARTO). Not for the tool-options bar, a dialog or a
## popover, which size their own rows. Returns the same Dictionary as `slider()`.
static func dock_slider(parent: Control, label_text: String, minimum: float, maximum: float,
		step: float, value: float, unit: String, on_change: Callable,
		tooltip: String = "", on_release: Callable = Callable()) -> Dictionary:
	return stack_slider_row(slider(parent, label_text, minimum, maximum, step, value, unit,
		on_change, tooltip, on_release))

# ---------------------------------------------------------------------------
# **The inputs had no styling of their own until 2026-09-07**, which is the
# input half of the owner's "all buttons and inputs are visually not the same".
# `choice()`, `toggle()` and `number()` each called `OptionButton.new()` /
# `CheckBox.new()` / `SpinBox.new()`, set a font size, and stopped -- not one
# `add_theme_stylebox_override` between the three -- so fill, border, corner
# radius and padding all came from `res://theme/dark_theme.tres`, whose own
# header dates it **2026-08-17** and says it was "authored against the mockup".
# That is the same mechanism the owner named for the buttons, one layer down.
#
# Measured against `design/mcp-2026-09-07/`, that resource's `SB_FieldNormal`
# is wrong in four ways at once:
#
# | | `dark_theme.tres` | canvas |
# |---|---|---|
# | fill | `#1a1b1d` | `var(--ins)`: `#191c1e` dark, `#eceae4` light |
# | border | 1 px `rgba(255,255,255,.14)` | **none** |
# | radius | 4 | `8px` pointer (`ENV:522`), `--rCtl:12px` tablet |
# | padding | `10px 6px` | `3px 9px` (`ENV:522`) |
#
# The fill is the one that is not merely off by three values. `#1a1b1d` is
# **not a `DccTheme` token** -- `sunken` is `#191c1e` -- so
# `DccShell._recolor_project_theme()`'s reverse lookup returns null for it and
# leaves it alone on a palette flip. Every field in the shell therefore stayed
# a near-black slab on the **light** palette, which is the preference this
# machine runs.
#
# Giving the widgets their own boxes retires that resource for them without
# touching `project.godot`, which this pass may not edit. Ground comes from
# `DccTheme.field_box()`; see its header for why it is a sibling of
# `button_box()` rather than an extension of it, and `DccTheme.outline()` is
# not touched here for the same reason the button pass did not touch it.
# ---------------------------------------------------------------------------

## `CheckBox`/`OptionButton` are both `BaseButton` in Godot 4, so they are real
## tap targets in their own right, not just row furniture -- floored to
## `role_px("btn_min_h")` on tablet for the same reason `action()` is (tier A:
## a single discrete tap, not one of a lit set).
static func toggle(parent: Control, label_text: String, value: bool,
		on_change: Callable, tooltip: String = "") -> CheckBox:
	var row := _row(parent, label_text, tooltip)
	var cb := CheckBox.new()
	cb.button_pressed = value
	cb.focus_mode = Control.FOCUS_NONE
	var fs := DccTheme.role_px("fs_prose") if DccTheme.is_tablet() else DccTheme.FS_SMALL
	cb.add_theme_font_size_override("font_size", fs)
	if DccTheme.is_tablet():
		cb.custom_minimum_size.y = DccTheme.role_px("btn_min_h")
	cb.toggled.connect(func(v: bool): on_change.call(v))
	## **Paint.** `dark_theme.tres` points all four `CheckBox` styleboxes at
	## `SB_FieldDisabled` -- one bordered, rounded, 10x6-padded slab, identical
	## in every state -- so a toggle carried a *field's* chrome it is not a
	## field, and had no hover feedback at all because normal and hover were
	## the same resource. The canvas draws no box behind a toggle row.
	##
	## `StyleBoxEmpty` rather than a transparent `StyleBoxFlat`: it holds no
	## colour, so it cannot go stale on a palette flip and needs no entry in
	## `DccShell._THEME_STYLEBOX_OVERRIDES`, which this pass may not edit.
	for state in ["normal", "hover", "pressed", "hover_pressed", "disabled", "focus"]:
		cb.add_theme_stylebox_override(state, DccTheme.empty())
	_palette_watch(cb, func() -> void: _paint_switch(cb))
	## **The spacer goes BEFORE the box, and the label is allowed to grow.**
	##
	## `_row` clips its label to `ROW_LABEL_W` (132) and every other control
	## this file builds — `slider`, `choice`, `value` — puts an EXPANDING
	## control after it, so the label's clip is invisible: the row is full and
	## the value sits on the right edge, which is what `_row`'s own comment
	## describes ("Only the *value* on the right").
	##
	## A toggle had neither. The check box is intrinsically sized, so it hugged
	## the clipped label and left the rest of the row empty — and any label
	## longer than 132 px was cut mid-word for no reason, with the space to fix
	## it sitting unused two pixels to the right. Measured on the OnePlus 6T:
	## `Types compete with each o…` with the box on top of the cut and half the
	## row blank.
	##
	## Letting the label expand takes the slack, and moving the spacer ahead of
	## the box right-aligns it into the value column where every other control
	## already lives. 27 toggles across nine files get their full label and a
	## consistent right edge.
	var lbl := row.get_child(0) as Control
	if lbl != null:
		lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	## Lane GRID 2026-09-13: the spacer is inert once the label above is
	## already `SIZE_EXPAND_FILL` -- both would share the row's leftover
	## width, and the checkbox's final left edge is `label_final + sep +
	## spacer_final + sep`, a sum invariant to how that split lands (the
	## spacer draws nothing and holds no minimum of its own), so dropping it
	## moves not one visible pixel on any geometry with slack to give. What
	## it costs with NO slack is one more `separation` (8) baked into the
	## row's own MINIMUM-size sum for nothing rendered -- measured as a
	## portrait-dock driver: a toggle row (label 132 + 2 seps + the
	## intrinsically-sized `CheckBox`) held at 188 against a compacted
	## slider row's 172 (`_wrap_slider_cell`, `world_workspace.gd`), which
	## was this dock's own remaining reason Terrain/Climate missed 232 px
	## after that reflow and `DccTheme.header()`'s own elide fix -- measured
	## by `_worldportraitgrid_probe.gd`'s driver walk, not guessed. Tablet
	## portrait only, matching every other change of this shape here:
	## desktop, laptop, landscape tablet and phone toggles keep the spacer
	## and are BYTE-IDENTICAL to HEAD, same child count, same nodes.
	##
	## **2026-11-23 (OUTSTANDING "DccWidgets.toggle() spacer not re-run on rotation"): no toggle has the spacer now, on any
	## form.** A row built in landscape kept its spacer through a rotation to portrait (this ran once, at build), so its
	## minimum still carried the extra `separation`. Since the spacer is inert wherever there is slack, dropping it
	## everywhere is the one change a rotation cannot get wrong; the right edge is the label's expansion, asserted by
	## `tools/shell_batch_a_drive.gd` (the box's right edge is the row's right edge on every form).
	row.add_child(cb)
	return cb

## A labelled dropdown row; returns the `OptionButton` (preselected at index
## `selected`). Styling is the canvas's `--ins` chip -- see the paint notes
## inside; `on_change` is the caller's callback for a changed selection.
static func choice(parent: Control, label_text: String, options: Array, selected: int,
		on_change: Callable, tooltip: String = "") -> OptionButton:
	var row := _row(parent, label_text, tooltip)
	var ob := OptionButton.new()
	ob.focus_mode = Control.FOCUS_NONE
	ob.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var fs := DccTheme.role_px("fs_prose") if DccTheme.is_tablet() else DccTheme.FS_SMALL
	ob.add_theme_font_size_override("font_size", fs)
	if DccTheme.is_tablet():
		ob.custom_minimum_size.y = DccTheme.role_px("btn_min_h")
	for o in options:
		ob.add_item(String(o))
	ob.selected = selected
	## **Paint.** A closed dropdown is the canvas's `--ins` chip exactly --
	## `ENV:522` is `min-height:var(--ctl);border-radius:8px;
	## background:var(--ins);padding:3px 9px` -- so its ground is
	## `DccTheme.field_box()` and its padding is `chip_pad_x`/`chip_pad_y`,
	## whose pointer half (9/3) is that declaration verbatim and whose tablet
	## half (16/9) is already the canvas-derived touch figure.
	##
	## **Ink is one step brighter than a button's, and that is the design.** A
	## dropdown shows a *value* (`color:var(--ink)` on the chip's own label
	## span) where a secondary button shows a *label* (`color:var(--sec)`).
	## Hover moves to `var(--acc)`, the `style-hover` the canvas puts on every
	## `--ins` chip, and disabled drops to `var(--dis)` over a held ground --
	## the undo/redo pair's own measured behaviour.
	##
	## **The caret is the stock `arrow` under `modulate_arrow`, not a drawn
	## texture, and the trade is stated.** That constant makes `OptionButton`
	## paint its arrow in the current draw mode's *font colour*, so the caret
	## follows `font_color`/`font_hover_color` -- both names
	## `DccShell._recolor_subtree()` walks -- and survives a palette flip with
	## no repaint hook at all. What it costs: the canvas draws the caret one
	## step dimmer than the value (`color:var(--faint)`, `ENV:525`) and this
	## draws them at the same ink. An `ImageTexture` caret would match that and
	## then go stale, exactly as `_style_popup_marks()`'s marks do.
	var chip_x := DccTheme.role_px("chip_pad_x")
	var chip_y := DccTheme.role_px("chip_pad_y")
	for state in ["normal", "hover", "pressed", "disabled", "focus"]:
		ob.add_theme_stylebox_override(state,
			DccTheme.field_box(state, chip_x, chip_y))
	ob.add_theme_color_override("font_color", DccTheme.c("text_bright"))
	ob.add_theme_color_override("font_hover_color", DccTheme.c("accent"))
	ob.add_theme_color_override("font_pressed_color", DccTheme.c("accent"))
	ob.add_theme_color_override("font_focus_color", DccTheme.c("text_bright"))
	ob.add_theme_color_override("font_disabled_color", DccTheme.c("text_ghost"))
	ob.add_theme_constant_override("modulate_arrow", 1)
	## **`fit_to_longest_item` is not touched.** `DccShell.dock_fit()` and
	## `phone_fit()` clear it on expanding dropdowns inside a dock and leave it
	## set everywhere else; it is load-bearing in three places and none of them
	## is paint.
	ob.item_selected.connect(func(i: int): on_change.call(i))
	style_popup(ob.get_popup())
	row.add_child(ob)
	return ob

## The canvas's own menu panel, read off `DCC shell 1920`'s open Assets menu,
## `DCC Cartography style 1920`'s open File menu and `DCC shell tablet 2560`'s
## open Data menu:
##
##   background:#121314; border:1px solid rgba(255,255,255,.14);
##   box-shadow:0 14px 34px rgba(0,0,0,.55); padding:5px 0
##   item     padding:6px 14px               (tablet: 9px 18px, min-height 44)
##   label    font-size:11.5px prose         (tablet: 14px)
##   band     font:9px Plex;.18em;#5f6468    (tablet: 11px)
##   rule     rgba(255,255,255,.09), margin:5px 0
##   open row background:rgba(224,163,74,.10);color:#e8ebec
##
## Lives here rather than on `DccShell` because it serves every `PopupMenu` in
## the shell, not only the seven program menus: `choice()` above opens one on
## every dropdown, and until 2026-08-25 those were stock Godot.
## Opens `popup` anchored under `anchor` (main-viewport space, which is what
## an embedded popup's rect is in) and KEEPS IT ON SCREEN (2026-09-24): below
## the anchor if it fits, flipped above it if it does not, clamped
## horizontally, and its height capped at the visible area -- a popover whose
## content outgrows that scrolls or clips inside its own frame rather than
## running off the window. Every hand-anchored popover routes through here;
## before this, `layers_popover.gd` and the landmark funnel each computed a
## bare "below the trigger" rect and grew off the bottom of a short window.
static func popup_anchored(popup: Window, anchor: Rect2, width: int, gap: int = 4) -> void:
	var tree := popup.get_tree()
	var bounds: Rect2 = tree.root.get_visible_rect() if tree != null else Rect2(Vector2.ZERO, Vector2(1e6, 1e6))
	var margin := 4.0
	var want_h := popup.get_contents_minimum_size().y
	var h := minf(want_h, bounds.size.y - 2.0 * margin)
	var w := minf(float(width), bounds.size.x - 2.0 * margin)
	var y := anchor.end.y + gap
	if y + h > bounds.end.y - margin:
		var above := anchor.position.y - gap - h
		y = above if above >= bounds.position.y + margin else bounds.end.y - margin - h
	var x := clampf(anchor.position.x, bounds.position.x + margin, bounds.end.x - margin - w)
	popup.popup(Rect2i(Vector2i(int(x), int(y)), Vector2i(int(w), int(h))))


## The smallest remembered window size this shell will restore or save.
## Labelled judgement: below every size a window here is authored at (the
## smallest is `place_editor_window.gd`'s 340 x 420 minimum), and far above
## the degenerate sizes a window can hold before it is laid out.
const WINDOW_SIZE_FLOOR := Vector2i(200, 150)

## Whether `sz` is a size a person could have chosen for `dlg`: at least
## `WINDOW_SIZE_FLOOR` and the window's own `min_size`.
##
## **Why (owner report 2026-09-28, "a new project in a fresh instance: the
## setup menu doesn't load and the program seems to freeze").** The owner's
## `cartalith_settings.cfg` held `new_world_dialog@desktop=Vector2i(1, 1)`.
## That dialog sets no `min_size`, so the restore clamp let 1 x 1 through, and
## every New world opened as a 1-pixel exclusive modal: no form, no Create,
## and the shell behind it blocked -- a freeze to the eye. Hiding it then
## saved 1 x 1 back, so the state healed never. How the first 1 x 1 was
## written is not known; this check stops it being restored or saved again,
## whatever wrote it. `_newproj_probe.gd --real-click 1` reproduced it from a
## cold start. Must never shrink or reject a size the user dragged to that
## is at or above the window's own minimum.
static func _window_size_ok(dlg: Window, sz: Vector2i) -> bool:
	return sz.x >= maxi(WINDOW_SIZE_FLOOR.x, dlg.min_size.x) \
		and sz.y >= maxi(WINDOW_SIZE_FLOOR.y, dlg.min_size.y)

## Where a tool window's size is remembered: its script, and the density it
## is used at, so a tablet size never lands on a desktop window.
static func window_key(dlg: Window) -> String:
	var s: Script = dlg.get_script()
	var name := s.resource_path.get_file().get_basename() if s != null else dlg.title
	return "%s@%s" % [name, "tablet" if DccTheme.is_tablet() else "desktop"]

## The size this shell wanted for a window and the smaller one it could give it (`note_fit`), on the window.
const _FIT_META := "_dcc_fit"

## Records that `dlg` was just cut to its present size from `had`, to fit the main window.
static func note_fit(dlg: Window, had: Vector2i) -> void:
	dlg.set_meta(_FIT_META, [had, dlg.size])

## `dlg`'s size as its user has it: an axis still at what a fit cut it to reads as it was before the cut, an axis resized
## since (the grip, the border) as it is. So a window shrunk for a while is not remembered as a size somebody chose
## (2026-12-27, `_vsd_resize_probe.gd --wleg saved`: New World at 1020 x 780 came back 1020 x 604).
static func user_size(dlg: Window) -> Vector2i:
	var out := dlg.size
	if dlg.has_meta(_FIT_META):
		var fit: Array = dlg.get_meta(_FIT_META)
		var had: Vector2i = fit[0]
		var got: Vector2i = fit[1]
		if out.x == got.x:
			out.x = had.x
		if out.y == got.y:
			out.y = had.y
	return out

## Desktop and tablet tool windows (2026-09-24, UX review): a VISIBLE resize
## grip in the bottom-right corner -- the only resize affordance was Godot's
## invisible 4 px border band -- and the window's size remembered across
## sessions. Restored here (clamped to the screen, never below `min_size`),
## saved when the window closes rather than on every drag step. The grip is
## the last item of the dialog's button row; on a tablet it is floored at the
## touch target.
static func _desktop_window_size(dlg: AcceptDialog) -> void:
	if dlg.has_meta("_dcc_sized"):
		return
	dlg.set_meta("_dcc_sized", true)
	## A window whose author named no least size keeps half of its first one: with none it could be pulled to 1 x 1.
	if dlg.min_size == Vector2i.ZERO:
		dlg.min_size = dlg.size / 2
	var key := window_key(dlg)
	var saved := DccSettings.window_size(key)
	## A saved size under the floor is not a size anyone chose, so it is
	## ignored and the window keeps its authored size (see `_window_size_ok`).
	if saved != Vector2i.ZERO and _window_size_ok(dlg, saved):
		var room := Vector2i(dlg.get_tree().root.get_visible_rect().size) if dlg.is_inside_tree() else saved
		dlg.size = Vector2i(clampi(saved.x, dlg.min_size.x, maxi(dlg.min_size.x, room.x)),
			clampi(saved.y, dlg.min_size.y, maxi(dlg.min_size.y, room.y)))
		note_fit(dlg, saved)
	dlg.visibility_changed.connect(func() -> void:
		## Closing: the window takes back its user's size, so that is what is remembered and what it next opens at.
		if not dlg.visible and dlg.has_meta(_FIT_META):
			dlg.size = user_size(dlg)
			dlg.remove_meta(_FIT_META)
		## In units of the main window, whatever scale a window of its own has: that is what it opens docked with.
		var kept := Vector2i((Vector2(dlg.size.max(_least_size(dlg))) / dlg.content_scale_factor).round())
		if not dlg.visible and _window_size_ok(dlg, kept):
			DccSettings.set_window_size(key, kept)
		elif dlg.visible:
			_grow_to_content(dlg))
	var px := DccTheme.role_px("btn_min_h") if DccTheme.is_tablet() else 14
	var grip := Control.new()
	grip.custom_minimum_size = Vector2(px, px)
	grip.size_flags_vertical = Control.SIZE_SHRINK_END
	grip.mouse_default_cursor_shape = Control.CURSOR_FDIAGSIZE
	grip.tooltip_text = "Drag to resize"
	## At the right end of the dialog's own button row -- the window's real
	## bottom-right corner. A child of the dialog itself, even an internal one,
	## is stretched over the whole content area by `AcceptDialog`.
	dlg.get_ok_button().get_parent().add_child(grip)
	grip.draw.connect(func() -> void:
		var c := DccTheme.c("text_faint")
		var s := grip.size
		for k in [0.3, 0.6, 0.9]:
			grip.draw_line(Vector2(s.x * (1.0 - k), s.y - 2.0), Vector2(s.x - 2.0, s.y * (1.0 - k)), c, 1.0))
	grip.gui_input.connect(func(ev: InputEvent) -> void:
		if ev is InputEventMouseMotion and ((ev as InputEventMouseMotion).button_mask & MOUSE_BUTTON_MASK_LEFT) != 0:
			var want := Vector2(dlg.size) + (ev as InputEventMouseMotion).relative
			dlg.size = Vector2i(want).max(_least_size(dlg))
			grip.accept_event())


## What the title bar takes above a window.
static func _title_room(dlg: Window) -> Vector2i:
	return Vector2i(0, 0 if dlg.borderless else dlg.get_theme_constant("title_height", "Window"))


## The smallest size at which `dlg` still shows all it holds: its own `min_size` and what its content needs now, as far as the
## main window, or the screen of a window of its own, has room.
static func _least_size(dlg: Window) -> Vector2i:
	if not dlg.is_inside_tree(): return dlg.min_size
	var room := Vector2i(dlg.get_tree().root.get_visible_rect().size) - _title_room(dlg) if dlg.is_embedded() \
			else PopoutHost.full_rect(DisplayServer.screen_get_usable_rect(dlg.current_screen)).size
	return dlg.min_size.max(Vector2i((dlg.get_contents_minimum_size() * dlg.content_scale_factor).ceil()).min(room))


## Makes a window that has just opened at least as large as its content needs, as far as the main window has room, and keeps its
## middle. `phone_window()` takes that growing away from Godot (`wrap_controls`), which has no such limit; without it a body
## wider than the authored size ran over the frame. Two frames late: the content's minimum is right only once it is laid out.
static func _grow_to_content(dlg: Window) -> void:
	for _i in 2:
		await dlg.get_tree().process_frame
		if not is_instance_valid(dlg) or not dlg.visible: return
	var top := _title_room(dlg)
	var room := Vector2i(dlg.get_tree().root.get_visible_rect().size) - top
	var want := dlg.size.max(_least_size(dlg))
	if want != dlg.size:
		var by := want - dlg.size
		dlg.size = want
		if dlg.is_embedded():
			dlg.position = (dlg.position - by / 2).clamp(top, top + room - want.min(room))


## Applies the shell's menu look to one `PopupMenu`: bordered panel with the
## canvas shadow, item padding, row pitch via `v_separation` (with a matching
## hover `expand_margin`), amber hover instead of Godot's blue, and the titled
## separator band. Safe to call again on a palette flip.
static func style_popup(popup: PopupMenu) -> void:
	var touch := DccTheme.is_touch()
	var panel := DccTheme.panel("panel",
		{"left": 1, "right": 1, "top": 1, "bottom": 1})
	panel.border_color = DccTheme.c("border")
	panel.shadow_color = Color(0, 0, 0, 0.55) if DccTheme.is_dark() \
		else Color(0.137, 0.141, 0.122, 0.16)
	## No shadow on the phone (6T device pass 2026-12-12, frames `s87_width.jpg`, `s108_dd.jpg`): there the 34 px blur,
	## at the phone's scale, drew as a solid black block round the Map width list, 44 x 26 x 62 half-frame px on its
	## left, top and bottom, i.e. the shadow's 34 px less and plus its 14 px offset times the scale. The phone draws
	## its sheets flat anyway; desktop and tablet keep the canvas shadow, unchanged.
	panel.shadow_size = 0 if DccTheme.is_phone() else 34
	panel.shadow_offset = Vector2(0, 14)
	var pad_y := DccTheme.menu("pad_y", touch)
	var pad_x := DccTheme.menu("pad_x", touch)
	panel.content_margin_top = pad_y
	panel.content_margin_bottom = pad_y
	## `padding:6px 14px` on the canvas's item is horizontal padding on the
	## *row*, and `PopupMenu` has no such constant -- it draws from the panel's
	## own content margin plus `item_start_padding`. Both were 0/2, which is
	## why every menu in the shell sat about 10 px tighter to its edge than the
	## canvas draws it.
	panel.content_margin_left = pad_x
	panel.content_margin_right = pad_x
	popup.add_theme_stylebox_override("panel", panel)
	popup.add_theme_color_override("font_color", DccTheme.c("text"))
	popup.add_theme_color_override("font_disabled_color", DccTheme.c("text_ghost"))
	## The engine's own accelerator text is hidden and redrawn by `_hook_accel_draw` (Ruling IY item 6).
	popup.add_theme_color_override("font_accelerator_color", Color(0, 0, 0, 0))
	## Item labels are prose (`font-size:11.5px`); only the shortcut column is
	## Plex, and `PopupMenu` draws that column from the same font, so this
	## follows the label rather than the shortcut.
	var fs := DccTheme.menu("fs_item", touch)
	popup.add_theme_font_size_override("font_size", fs)
	## **Row pitch.** `PopupMenu` sizes a row to its font height and nothing
	## else -- there is no per-item minimum -- so the canvas's `padding:6px 14px`
	## (a 28.7 px row) and the tablet's stated `min-height:44px` can only be
	## reached through `v_separation`. That constant is dead space *between*
	## rows, though, and the `hover` box is drawn on the row rect alone, so a
	## bare separation would give a tall menu with a short highlight bar. The
	## box's `expand_margin` claims the gap back, and the two together draw the
	## canvas's full-bleed padded row.
	##
	## Measured before this change: a desktop row was 21 px against the
	## canvas's 28.7, and a **tablet** row was the same 21 px against a stated
	## floor of 44 -- every menu row on the tablet was less than half a target.
	var f: Font = popup.get_theme_font("font")
	var line: float = f.get_height(fs) if f != null else float(fs)
	var gap: int = maxi(2, DccTheme.menu("pitch", touch) - int(ceil(line)))
	popup.add_theme_constant_override("v_separation", gap)
	## The highlighted item. Godot's stock `hover` box is a blue selection bar,
	## which is what a real menu capture showed 2026-08-25 -- the one saturated
	## colour anywhere in a shell whose entire palette is greys plus one amber.
	## The canvas's own hovered row is `background:rgba(224,163,74,.10);
	## color:#e8ebec` (and `rgba(164,101,15,.10)` / `#111210` in light) -- see
	## `DccTheme.menu_highlight()` for why that is not `accent_wash`.
	var hov := DccTheme.flat(DccTheme.menu_highlight())
	hov.expand_margin_top = gap / 2.0
	hov.expand_margin_bottom = gap / 2.0
	popup.add_theme_stylebox_override("hover", hov)
	popup.add_theme_color_override("font_hover_color", DccTheme.c("text_bright"))
	## **A labelled separator is the canvas's group band**, not a rule with a
	## caption: `padding:9px 14px 4px;font:9px 'IBM Plex Mono';
	## letter-spacing:.18em;color:#5f6468` over `STORAGE LOCATIONS`,
	## `ACTIVE PACK`, `EDIT`, `BATCH · n SELECTED`, `BUILD`, `IMPORT`, `EXPORT`,
	## `SOURCES` and `VALIDATION`. Godot draws that from `font_separator`,
	## `font_separator_size` and `font_separator_color`, none of which was set:
	## the band inherited the prose face at 13 px in `text_faint`, one size up
	## and one step bright, and every `add_separator()` in `menus.gd` was
	## unlabelled anyway.
	##
	## `phone_menu.gd`'s header names this as its own one honest shortfall --
	## "the moment a separator is given text it becomes a titled band with no
	## change to this file" -- so labelling them fixes the phone's L3 bands in
	## the same stroke.
	popup.add_theme_font_override("font_separator", DccTheme.mono(2))
	popup.add_theme_font_size_override("font_separator_size",
		DccTheme.menu("fs_group", touch))
	popup.add_theme_color_override("font_separator_color", DccTheme.c("text_ghost"))
	## `height:1px;background:rgba(255,255,255,.09);margin:5px 0` on the
	## canvas's own menu rules. `StyleBoxLine`, not `StyleBoxFlat`: a Flat box
	## in the `separator` slot fills the separator's whole reserved band.
	var sep := StyleBoxLine.new()
	sep.color = DccTheme.c("line_soft")
	sep.thickness = 1
	popup.add_theme_stylebox_override("separator", sep)
	_style_popup_marks(popup, fs)
	_hook_accel_draw(popup)
	## Re-applied on every open (2026-09-24). Every value above is a colour
	## BAKED from the palette active when this ran, and the top menus are built
	## before the saved theme is applied -- so on the light palette all seven
	## menu popups drew dark (`_menupop_probe.gd` measured 0.07 against the
	## light `panel` 0.98), and the theme walker does not reach a popup's
	## internal window. Restyling on `about_to_popup` makes a popup match the
	## palette at the moment it is seen, whatever happened in between. Every
	## call above is an override, so running this twice is harmless.
	if not popup.has_meta("_dcc_restyle_on_open"):
		popup.set_meta("_dcc_restyle_on_open", true)
		popup.about_to_popup.connect(func() -> void: style_popup(popup))
	## Preferences > Text size: the two font sizes written above are the base ones, and this runs again on every open, so
	## the factor is re-applied here or an opened menu would draw at 100 % (measured 2026-12-07: fs 11 under a 150 % factor).
	_TextSize.apply(popup, _TextSize.factor)
	## A popup `DccShell.phone_fit()` scaled keeps that scale through this re-style: it re-ran on the open and wrote the
	## desktop 14 px rows back, so a planner stage matrix's mode list opened at desktop size on the phone (6T pass
	## 2026-12-13, `f19_mode_dd`; 1080 x 2340: font 14, separation 26 after the fit had written 37 and 58). The same two
	## writes as the fit's own `OptionButton` branch.
	if popup.has_meta("_dcc_phone_unit"):
		var pu := float(popup.get_meta("_dcc_phone_unit"))
		popup.add_theme_constant_override("v_separation", int(round(22.0 * pu)))
		if pu != 1.0:
			popup.add_theme_font_size_override("font_size", maxi(1, int(round(popup.get_theme_font_size("font_size") * pu))))

## Ruling IY item 6 (owner, 2026-12-06): every popup's accelerator column reads "Ctrl+[", "Ctrl+=" and "Ctrl+-" as a
## keyboard prints them, where Godot prints its key names ("Ctrl+BracketLeft", "Ctrl+Equal", "Ctrl+Minus"). The engine has
## no hook for that text (`PopupMenu` draws `OS.get_keycode_string(accel)` itself), so `style_popup` makes its accelerator
## colour transparent and this draws `DccTheme.key_name(accel)` over the popup's own items control, right-aligned at the
## engine's own edge (the control's width less the `item_end_padding` constant). The item's accelerator is never touched,
## so the key still fires, a rebind still works (`Menus._bind_accelerator`) and the Keyboard reference still lists it.
## Must never: change or clear an item's accelerator; draw on a row that has none; run for a popup whose control is
## missing (a future Godot that renames `PopupMenuItems` leaves the engine text hidden and nothing drawn, which the
## `menu_visual_drive.gd` accelerator check reports as a failure).
static func _hook_accel_draw(popup: PopupMenu) -> void:
	var items := _popup_items_control(popup)
	if items == null or items.has_meta("_dcc_accel_draw"):
		return
	items.set_meta("_dcc_accel_draw", true)
	items.draw.connect(func() -> void: _draw_accels(popup, items))

## The `PopupMenuItems` control that draws a popup's rows (a child of its internal scroll container).
static func _popup_items_control(node: Node) -> Control:
	for c in node.get_children(true):
		if c is Control and c.get_class() == "PopupMenuItems":
			return c
		var found := _popup_items_control(c)
		if found != null:
			return found
	return null

## One accelerator per row that has one, in the row's own colour state. Row y follows the engine's own layout: each row is
## its content height (the font's, an icon's if taller, the separator style's for an unlabelled rule) plus `v_separation`.
static func _draw_accels(popup: PopupMenu, items: Control) -> void:
	var f: Font = popup.get_theme_font("font")
	var fs: int = popup.get_theme_font_size("font_size")
	var sep_f: Font = popup.get_theme_font("font_separator")
	var sep_fs: int = popup.get_theme_font_size("font_separator_size")
	var gap: float = popup.get_theme_constant("v_separation")
	var end_pad: float = popup.get_theme_constant("item_end_padding")
	var sep_h: float = popup.get_theme_stylebox("separator").get_minimum_size().y
	var y := gap / 2.0   ## the first row starts half a separation down (measured: all rows sat 7 px high at gap 13)
	var drawn: Array = []
	for i in popup.item_count:
		var h: float
		if popup.is_item_separator(i):
			h = sep_f.get_height(sep_fs) if popup.get_item_text(i) != "" else maxf(sep_h, 0.0)
		else:
			h = f.get_height(fs)
			var ic := popup.get_item_icon(i)
			if ic != null:
				h = maxf(h, float(ic.get_height()))
			if popup.is_item_checkable(i):
				h = maxf(h, float(popup.get_theme_icon("checked").get_height()))
		var accel := popup.get_item_accelerator(i)
		if accel != 0 and not popup.is_item_separator(i):
			var t := DccTheme.key_name(accel)
			var w := f.get_string_size(t, HORIZONTAL_ALIGNMENT_LEFT, -1, fs).x
			var col := popup.get_theme_color("font_disabled_color") if popup.is_item_disabled(i) 				else (popup.get_theme_color("font_hover_color") if popup.get_focused_item() == i 				else DccTheme.c("text_faint"))
			items.draw_string(f, Vector2(items.size.x - end_pad - w, y + (h - f.get_height(fs)) / 2.0 + f.get_ascent(fs)),
				t, HORIZONTAL_ALIGNMENT_LEFT, -1, fs, col)
			drawn.append({"i": i, "text": t, "w": w, "rect": Rect2(0.0, y, items.size.x, h)})
		y += h + gap
	## What was drawn and where, for `tools/menu_visual_drive.gd`'s frame check (it reads the pixels, not this).
	items.set_meta("_accel_rows", drawn)

## **The check column.** `GUI_GAP_REGISTER.md` §51 row 70: the canvas marks a
## chosen row with a typographic `●` and an unchosen one with `○`
## (`DccIcons.SYMBOLS["on"]`/`["off"]`, the same pair `phone_menu.gd` already
## draws in its own rows), and the shell was leaving Godot's stock radio and
## check icons -- a blue-tinted disc and a boxed tick from the engine's default
## theme, which is the last stock artwork left in a shell whose palette is greys
## plus one amber.
##
## Godot draws that column from four **theme icons**, so this is the one place
## a typographic mark has to arrive as a texture. Drawn rather than rasterised
## out of the font: a filled disc *is* `●` and a hairline ring *is* `○`, at the
## exact ink the palette says, repainted on a theme switch because
## `_recolor_subtree()` cannot reach inside a `Texture2D`.
##
## Sized to the item's own type (`fs`), so the marks scale with the tablet's
## 14 px rows the same way the labels beside them do.
static func _style_popup_marks(popup: PopupMenu, fs: int) -> void:
	var px := maxi(6, int(round(fs * 0.62)))
	var on := _round_dot(px, DccTheme.c("accent"))
	var off := _round_ring(px, DccTheme.c("text_ghost"))
	popup.add_theme_icon_override("radio_checked", on)
	popup.add_theme_icon_override("radio_unchecked", off)
	popup.add_theme_icon_override("checked", on)
	popup.add_theme_icon_override("unchecked", off)
	## The disabled pair exists too, and left alone it falls back to the stock
	## artwork -- the same "one row in twenty still draws the engine's own icon"
	## trap `style_popup()` itself was written to close.
	var dim := _round_dot(px, DccTheme.c("text_ghost"))
	popup.add_theme_icon_override("radio_checked_disabled", dim)
	popup.add_theme_icon_override("radio_unchecked_disabled", off)
	popup.add_theme_icon_override("checked_disabled", dim)
	popup.add_theme_icon_override("unchecked_disabled", off)

## `○` -- a hairline ring, the outlined twin of `_round_dot()`.
static func _round_ring(px: int, color: Color) -> ImageTexture:
	var n := _raster_px(px)
	var img := Image.create(n, n, false, Image.FORMAT_RGBA8)
	img.fill(Color(color.r, color.g, color.b, 0.0))
	var c := (n - 1) * 0.5
	var w: float = maxf(1.0, px / 9.0) * float(n) / float(px)  ## The stroke, ~1.2 px at 11 px type, in raster texels.
	for y in n:
		for x in n:
			var d := Vector2(x - c, y - c).length()
			## Coverage of a `w`-wide annulus whose outer edge is the disc rim.
			var a: float = minf(clampf(c - d + 0.5, 0.0, 1.0),
				clampf(d - (c - w) + 0.5, 0.0, 1.0))
			if a > 0.0:
				img.set_pixel(x, y, Color(color.r, color.g, color.b, a * color.a))
	return _presented(img, Vector2i(px, px))

## A labelled numeric row: a `SpinBox` over `[minimum, maximum]` with `step`,
## whose `value_changed` calls `on_change(v)`. Returns the `SpinBox`. Arrow ink
## is repainted on palette flips (see the paint notes inside).
static func number(parent: Control, label_text: String, minimum: float, maximum: float,
		step: float, value: float, on_change: Callable, tooltip: String = "") -> SpinBox:
	var row := _row(parent, label_text, tooltip)
	var sb := SpinBox.new()
	sb.min_value = minimum
	sb.max_value = maximum
	sb.step = step
	sb.value = value
	sb.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	if DccTheme.is_tablet():
		sb.custom_minimum_size.y = DccTheme.role_px("btn_min_h")
	sb.value_changed.connect(func(v: float): on_change.call(v))
	## **Paint.** A `SpinBox` is the worst-hit of the three, because it stacks
	## *two* of the stale theme's boxes: `SB_FieldNormal` on its `LineEdit` and
	## another behind each arrow, so a number row drew a bordered slab inside a
	## bordered slab. It was also the only control in `_row()` with **no font
	## size set at all**, so its field alone took the resource's 13 px while
	## every sibling in the same row is 11.
	##
	## `get_line_edit()` is the field, and touching only its theme is
	## deliberate: `DccWidgets.touch_focus_field()` attaches a script and
	## rewires `focus_mode` on that same node from `DccShell`, and the two are
	## disjoint -- no property either one sets is read by the other.
	##
	## The arrows get `StyleBoxEmpty`, which is both the canvas's composition
	## (`ENV:348` draws its stepper glyph on the `--ins` ground, not on a box
	## of its own) and the palette-safe choice, since an empty box holds no
	## colour to go stale. Their ink rides on `*_icon_modulate` -- `var(--sec)`
	## at rest, `var(--acc)` engaged, `var(--dis)` disabled, all off that same
	## canvas row -- and those eight names are *not* in
	## `DccShell._THEME_COLOR_OVERRIDES`, which is what `_palette_watch()` is
	## for.
	##
	## **No `SpinBox` constant is touched.** `field_and_buttons_separation`,
	## `buttons_width` and `set_min_buttons_width_from_icons` are the three
	## that would move the field's rect, and this pass is paint.
	style_spin(sb)
	row.add_child(sb)
	return sb

## Paint a `SpinBox` the way the canvas draws one. Extracted from `number()`,
## which was its only caller and therefore its only beneficiary.
##
## **The extraction is the fix.** `journey_planner_view.gd` builds four bare
## `SpinBox.new()`s inside custom rows -- a checkbox beside a field, which
## `number()`'s own row shape cannot express -- so they never reached this
## paint and took the stale project theme instead: measured at 81x29 on a
## `#f4f2ee` ground beside the 170x24 `#eceae4` chips this function produces.
##
## That is the third instance of one mistake in this shell: `_picker_button()`,
## the private window constructions, and now these. **"Every X" keeps meaning
## "every X that goes through the factory we knew about"**, and the remedy is
## the same each time -- make the paint callable without the layout.
static func style_spin(sb: SpinBox) -> void:
	var spin_x := DccTheme.role_px("chip_pad_x")
	var spin_y := DccTheme.role_px("chip_pad_y")
	var le := sb.get_line_edit()
	## The three field boxes are repainted on a palette flip below, not only built once: a box carries the colours of the palette
	## that was live when it was made, and a SpinBox built before the shell applied a stored light theme (the New World dialog is
	## built in `DccApp._ready`) stayed dark on the light palette -- tablet-portrait New world Width and Seed, 2026-11-23.
	le.add_theme_font_override("font", DccTheme.mono(0))
	le.add_theme_font_size_override("font_size",
		DccTheme.role_px("fs_readout") if DccTheme.is_tablet() else DccTheme.FS_TINY)
	## See `well()` for why `font_selected_color` is set by hand: the default
	## theme's white glyph on the light palette's `#d3bb99` selection band
	## measured 1.26:1.
	_palette_watch(le, func() -> void:
		for state in ["normal", "focus", "read_only"]:
			le.add_theme_stylebox_override(state, DccTheme.field_box(state, spin_x, spin_y))
		le.add_theme_color_override("font_color", DccTheme.c("text_bright"))
		le.add_theme_color_override("font_uneditable_color", DccTheme.quiet_ink())
		le.add_theme_color_override("font_placeholder_color", DccTheme.quiet_ink())
		le.add_theme_color_override("caret_color", DccTheme.c("accent"))
		le.add_theme_color_override("font_selected_color",
			DccTheme.c("text_bright")))
	## **Left, and `ENV:351` is why it is not right.** This line used to read
	## `le.alignment = HORIZONTAL_ALIGNMENT_RIGHT`, justified by "`text-align:
	## right` on the canvas's numeric readout (`ENV:351`)". That declaration is
	## real and the borrowing was not: `ENV:351` is
	##
	##   width:52px;flex:none;text-align:right;font:var(--m1) 'IBM Plex Mono'
	##
	## -- a **52 px fixed-width readout span with no ground at all**, sitting
	## between a slider and the row edge. Right-aligning a 52 px span moves its
	## digits by a few pixels. This field is a `SIZE_EXPAND_FILL` input:
	## measured in the New World dialog it is **388 px wide**, so the same
	## declaration moved a 36 px number 343 px away from its own label and left
	## the box it sits in empty. That is the owner's "minuscule glyph in the
	## bottom-right corner of an oversized empty box", and the frame that was
	## reported lost is the ground of a chip with nothing in it but corner.
	##
	## What a `SpinBox` *is* on the canvas is the `--ins` chip its dropdown
	## sibling is (`ENV:522`), whose value sits at the left and whose caret
	## sits at the right; the canvas's two real `<input>`s (`ENV:222`,
	## `ENV:498`) set no `text-align` at all. `DccWidgets.well()` -- every
	## other text field in this shell -- likewise leaves it default. So the
	## number now starts where the dropdown's value starts, one row above it,
	## and `_numglass_probe` asserts exactly that relationship rather than a
	## pixel column that any width change would move.
	le.alignment = HORIZONTAL_ALIGNMENT_LEFT
	for side in ["up", "down"]:
		for slot in ["_background", "_background_hovered", "_background_pressed",
				"_background_disabled"]:
			sb.add_theme_stylebox_override(side + slot, DccTheme.empty())
	_palette_watch(sb, func() -> void: _paint_spin_arrows(sb))

## The action a group commits with. §4 and §7 both put it *inside* the group it
## belongs to, never floating at the panel foot.
## An action: "Run stage 04", "commit pass", "Apply", "New seed".
##
## **Outlined, never filled** -- corrected 2026-08-25 against the canvas rather
## than against this file's own previous belief. `modal_button()` below used to
## justify itself by saying a dock action "draws a filled accent slab, which is
## the left dock's own run-this-pass affordance"; a search of
## `design/Cartalith DCC Shell.dc.html` for `background:#e0a34a` returns
## exactly one non-slider hit in the whole 1920-wide document, and it is a
## *selected layer row* in the layers popover, not a button. Every action in
## every artboard is the same chip:
##
##   padding:4px 10px; border:1px solid #e0a34a; color:#e0a34a   (primary)
##   padding:4px 10px; border:1px solid rgba(255,255,255,.16)    (secondary)
##
## So the distinction this helper drew against `modal_button()` was a
## distinction the design does not make. What survives is the padding: a dock
## action is `4px 10px`, a modal's is `8px 18px`. Radius was 2 and is now 0
## per §11's "Radius 0 everywhere".
## Marks an `action()` button so `DccShell.phone_fit()` can find it and swap the
## desktop chip for the 412 canvas's 48 dp pill. The *primary* flag rides along
## because the pill's two variants differ by fill, not by size.
const ACTION_META := "dcc_action_primary"

## IA-2 (Ruling IK, `MENU_REORGANISATION_PROPOSAL.md` 6.4, audit G-7): the meta key that marks a dock control as a
## command-index row. Its value is the Dictionary `as_command()` writes; `Workspace.command_rows()` is its only reader.
const COMMAND_META := "dcc_dock_command"

## Marks dock control `b` (a `Button`, a `CheckBox` toggle or an `OptionButton` choice) as the workspace command
## `slug`, so `CommandIndex` lists it as `dock:<domain>.<slug>` and a search press or a pinned chip runs THIS
## control (its own `pressed`, toggle or choice), never a second copy of what it does. `title` overrides the button
## text where that text changes with state or carries a count; empty means the text as built. `why_not`, when not
## empty, makes the row unpinnable with that reason (Ruling IK Q11: a command that asks for an argument or acts on
## a selection or a draft). Must never change the control itself: it only writes the meta. Returns `b`.
## An empty `title` takes the button's text NOW, at build: the phone's later fit pass draws dock buttons in capitals
## (measured 2026-11-29: "NEW SEED" in the phone index), and a title read after it would be the styling.
static func as_command(b: Control, slug: String, title: String = "", why_not: String = "") -> Control:
	if title == "" and b is Button:
		title = (b as Button).text
	b.set_meta(COMMAND_META, {"slug": slug, "title": title, "why_not": why_not})
	return b

## The group of every control that sets a generation parameter, and the meta that says which.
const PARAM_GROUP := &"dcc_param_controls"
const PARAM_META := &"dcc_param_key"

## Marks `c` as the control of generation parameter `key` (`EngineBridge.param_keys()`), wherever it stands: the WORLD dock, the
## New world form, CIVIL. **Search offers a setting only while such a control exists** (Ruling LC item 43,
## `CommandIndex._add_parameters`), and picking it there leads to this control (`DccShell.reveal_param`). So a control for a
## parameter that is not marked cannot be found, and a mark on anything else would lie. Returns `c`.
static func as_param(c: Control, key: String) -> Control:
	c.set_meta(PARAM_META, key)
	c.add_to_group(PARAM_GROUP)
	return c

## The control marked for parameter `key`, or null while there is none. The last one in the tree: a dock category that builds its
## controls only when it is opened is marked itself (CIVIL's Military), and its control, once there, lies inside it.
static func param_control(tree: SceneTree, key: String) -> Control:
	var found: Control = null
	for c in tree.get_nodes_in_group(PARAM_GROUP):
		if String(c.get_meta(PARAM_META, "")) == key and not c.is_queued_for_deletion():
			found = c
	return found

## §57's tier A: "commit/discard, transport, speed" -- the single factory
## behind all of them, so `role_px("btn_min_h")` (`[0, 44]`) resolved here
## reaches every one at once rather than needing a per-call-site fix. Padding
## grows with it (`btn_pad_x`/`btn_pad_y`, `[11, 18]`/`[3, 9]`) so a 44 px-tall
## button does not read as a tiny label adrift in a tall box; the desktop
## figures (14/4) are this factory's own literals, independent of `ROLE`'s
## tablet pair. Both are canvas figures: the `--btnH` census (14 nodes,
## `LARGE_ITEM_RULINGS.md`'s "Ruling G, made and WITHDRAWN the same hour")
## found y=4 on 10 of 14 and x=14 the only plurality, 5 of 14. y was already
## this value; x moved from the prior 10 to match, 2026-09-08 -- guarded by
## `_ds03fit_probe`/`_ds03shot_probe` since it is a reflow change (see the
## DS-03 paragraph below).
static func action(parent: Control, text: String, on_press: Callable,
		primary: bool = false) -> Button:
	var b := Button.new()
	b.text = text
	## DS-03's reflow. A `Button`'s minimum width is the width of its whole
	## label, and eight `action()` call sites carry a *sentence* -- the
	## cross-reference signposts, "Claim hatching and the influence ramp ->
	## Layers > Claim hatch" and its seven siblings. Measured, that one is
	## 753 px of minimum inside a 400 px dock; the dock's `ScrollContainer`
	## has `horizontal_scroll_mode = SCROLL_MODE_DISABLED`, which folds the
	## child's minimum into the container's own, so the number propagated all
	## the way out and the left dock *grew* to swallow the map (measured
	## 400 -> 555 px on CIVIL > Factions, 400 -> 1589 px on CARTO > Labels).
	## That is the fourth instance of `MISTAKES.md`'s disabled-axis trap.
	##
	## Wrapping rather than clipping, because the owner's DS-03 ruling is
	## "keep everything, reflow only": an ellipsis would delete the half of
	## the sentence that names the destination. In a column a wrapped button
	## still draws at the full dock width -- it is `SIZE_FILL` there and
	## autowrap only lowers its *minimum* -- so the eight that did not fit move
	## and nothing else does.
	##
	## **Only in a column, and this guard was added after measuring the damage
	## without it.** `set_tool_options()` hands this factory the tool-options
	## bar's own `HBoxContainer` (a tool row such as the Way, Route, Conflict,
	## Territory or Lasso row builds `✓ Commit` and `Discard` straight into `row`;
	## WORLD's idle row built five buttons there until Ruling DZ), and there a collapsed minimum is
	## exactly the wrong answer: the row shares its width between children, so
	## every label wrapped and the 40 px band grew to **265 px**, taking 225 px
	## off the map on both WORLD modes. Measured, not reasoned -- the first
	## version of this line had no guard and `_ds03shot_probe.gd` caught it.
	## This is `MISTAKES.md`'s `clip_text` entry in its other form: a text
	## control's minimum width is load-bearing wherever a sibling competes for
	## the same axis.
	## `GridContainer` was missing from the first version of this guard and a
	## verifier caught it: a grid shares its width between COLUMNS exactly as an
	## `HBoxContainer` shares it between children, but it is neither a
	## `BoxContainer` nor an `HFlowContainer`, so its buttons wrapped. The test
	## is "does a sibling compete for my width", not "which class is my parent",
	## and `GridContainer` answers yes.
	var horizontal_parent := (parent is BoxContainer and not (parent as BoxContainer).vertical) 		or parent is HFlowContainer 		or parent is GridContainer
	if not horizontal_parent:
		b.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	b.focus_mode = Control.FOCUS_NONE
	b.set_meta(ACTION_META, primary)
	var act_tablet := DccTheme.is_tablet()
	b.custom_minimum_size.y = DccTheme.role_px("btn_min_h") if act_tablet else 26
	b.add_theme_font_size_override("font_size",
		DccTheme.role_px("fs_readout") if act_tablet else DccTheme.FS_SMALL)
	b.add_theme_font_override("font", DccTheme.mono(1))
	## **Filled, rounded, four distinct states** -- this block was the whole of
	## the owner's 2026-09-07 "all buttons and inputs are visually not the same".
	##
	## What stood here drew `DccTheme.outline(edge)`: a hairline rectangle with
	## `Color(0, 0, 0, 0)` for a fill and, because `outline()` never calls
	## `set_corner_radius_*`, square corners. The canvas draws neither. It fills
	## (`var(--acc)` primary, `var(--ins)` secondary), it rounds (8 px pointer,
	## `--rCtl:12px` tablet), and it puts **no border on either variant** -- 0 of
	## its `--ins` chips carry a `border:` declaration. See
	## `DccTheme.button_box()` for every measurement and for why the fix could
	## not go in `outline()`, which 30 sites share and only four of them buttons.
	##
	## The colour half lives here rather than in the factory because Godot takes
	## font colours as per-state overrides on the `Button`; the two halves are
	## one design and must be read together.
	##
	## Ink follows the fill, which is the actual repair: primary text was
	## `c("accent")` -- amber on nothing -- and is now `accent_ink` on the amber
	## ground, the pairing the canvas writes as `color:var(--accInk)` and which
	## measures **8.60:1** dark / 4.30:1 light. Secondary is `--sec` =
	## `text_secondary` (7.58:1 / 8.87:1). The hover ink is measured too, not
	## invented: the canvas's `style-hover` on an `--ins` chip is
	## `color:var(--acc)`, so a secondary hovers to accent and a primary holds
	## `accent_ink` while its *fill* lifts.
	##
	## **`disabled` no longer shares a box with `normal`.** That sharing is why a
	## disabled action read as an enabled one, which is a correctness defect
	## rather than a cosmetic one: nothing on screen distinguished a control you
	## could press from one you could not.
	b.add_theme_color_override("font_color",
		DccTheme.c("accent_ink") if primary else DccTheme.c("text_secondary"))
	b.add_theme_color_override("font_hover_color",
		DccTheme.c("accent_ink") if primary else DccTheme.c("accent"))
	b.add_theme_color_override("font_pressed_color",
		DccTheme.c("accent_ink") if primary else DccTheme.c("accent"))
	b.add_theme_color_override("font_disabled_color", DccTheme.c("text_ghost"))
	var pad_x := DccTheme.role_px("btn_pad_x") if act_tablet else 14
	var pad_y := DccTheme.role_px("btn_pad_y") if act_tablet else 4
	for state in ["normal", "hover", "pressed", "disabled"]:
		b.add_theme_stylebox_override(state,
			DccTheme.button_box(primary, state, pad_x, pad_y))
	b.pressed.connect(on_press)
	parent.add_child(b)
	return b

## The button a *modal* commits or dismisses with -- "Cancel" / "Open
## selected" / "Use this folder" on the two file-dialog screens in
## `design/Cartalith DCC Shell.dc.html`.
##
## The same outline `action()` now draws, at the modal's own larger padding:
## `padding:8px 18px;border:1px solid #e0a34a;color:#e0a34a;font-size:12px` on
## "Open selected", `rgba(255,255,255,.16)` on "Cancel". The paragraph that
## used to sit here claimed a dock action was a filled accent slab and that
## keeping the two apart was the point -- see `action()` above for why that was
## wrong about the canvas. The two are the same chip at two sizes.
## §57 tier A: a modal's Open/Cancel pair is exactly "commit/discard" at a
## larger size, so it takes `role_px("btn_min_h")` the same way `action()`
## does. `open_project_dialog.gd`'s Welcome gate is the one modal the tablet
## probe actually opens by default, and its "Open selected"/"Continue without
## a world" pair (30 px) was two of the small number of genuine violations
## left standing after every dock fix, because the factory itself, not a call
## site this pass owns, was where the figure lived.
static func modal_button(parent: Control, text: String, on_press: Callable,
		primary: bool = false) -> Button:
	var b := Button.new()
	b.text = text
	b.focus_mode = Control.FOCUS_NONE
	var modal_h := float(DccTheme.role_px("btn_min_h")) if DccTheme.is_tablet() else 30.0
	b.custom_minimum_size = Vector2(0, modal_h)
	b.add_theme_font_size_override("font_size", DccTheme.FS_BODY)
	## Same repair as `action()`, and for the same reason: the paragraph above
	## already says these two are "the same chip at two sizes", so when `action()`
	## became a filled rounded button this had to move with it or the modals would
	## have become the only square hairline buttons left in the shell. It keeps
	## its own 18/8 padding -- that is the "two sizes" half of the claim and it is
	## unchanged -- and takes the shared fill, radius and four-state model.
	b.add_theme_color_override("font_color",
		DccTheme.c("accent_ink") if primary else DccTheme.c("text_secondary"))
	b.add_theme_color_override("font_hover_color",
		DccTheme.c("accent_ink") if primary else DccTheme.c("accent"))
	b.add_theme_color_override("font_pressed_color",
		DccTheme.c("accent_ink") if primary else DccTheme.c("accent"))
	b.add_theme_color_override("font_disabled_color", DccTheme.c("text_ghost"))
	for state in ["normal", "hover", "pressed", "disabled"]:
		b.add_theme_stylebox_override(state,
			DccTheme.button_box(primary, state, 18, 8))
	b.pressed.connect(on_press)
	parent.add_child(b)
	return b

## §4.5's tool palette. One square icon button, toggle-style, joined into
## `group` (a shared `ButtonGroup` -- `DccApp.tool_group`, the SAME instance
## across every domain's TOOLS block) so arming a tool anywhere disarms it
## everywhere else, and switching domains never loses the armed state: the
## button that's actually pressed simply isn't present in whichever domain's
## dock isn't currently visible. That is the whole mechanism `UI_SHELL_DESIGN
## .md`'s "one tool is armed at a time, globally" needs -- no extra
## bookkeeping beyond every tool button belonging to one group.
##
## The two metas are the phone's half of this widget, and they live here
## because this is the file that knows the glyph's *name* -- an `ImageTexture`
## rasterised at 15 px cannot be grown afterwards without resampling, so
## `DccShell.phone_fit()` has to re-render from the SVG, and for that it needs
## the name back. `TOOL_CAPTION_META` is set by `tools_block()` only; see there
## for why the feature picker does not get one.
const TOOL_GLYPH_META := "dcc_tool_glyph"
## Meta key: the short caption `tools_block()` draws under a tool glyph, read by
## `DccShell.phone_fit()`. Absent on buttons that get no caption.
const TOOL_CAPTION_META := "dcc_tool_caption"

## One square toggle tool button in `group`: calls `on_armed` when it becomes
## pressed. Stamps [`TOOL_GLYPH_META`] so the phone can re-render the glyph at a
## larger size. Mutually exclusive arming comes from the shared `ButtonGroup`.
static func tool_button(parent: Control, glyph: String, label_text: String,
		group: ButtonGroup, on_armed: Callable) -> Button:
	var b := Button.new()
	b.toggle_mode = true
	b.button_group = group
	b.focus_mode = Control.FOCUS_NONE
	b.tooltip_text = label_text
	b.set_meta(TOOL_GLYPH_META, glyph)
	## A square icon tool button is a discrete single-tap target -- tier A --
	## the same as `action()`, floored to `role_px("btn_min_h")` on both
	## dimensions on tablet rather than the desktop's fixed `30x30`.
	var tb_size := DccTheme.role_px("btn_min_h") if DccTheme.is_tablet() else 30
	b.custom_minimum_size = Vector2(tb_size, tb_size)
	b.icon = DccIcons.get_icon(glyph, 15)
	b.expand_icon = false
	## `Button.icon_alignment` defaults to LEFT, and an icon-only button draws its icon at the left
	## of its content box -- measured 7.5 px left of centre in a 30 px cell (`_alignment_probe.gd`,
	## owner finding 2026-10-26). CENTER puts the icon box on the cell's centre on both axes; the
	## phone's stacked icon-over-caption layout (`phone_fit`) is centred horizontally by it too.
	b.icon_alignment = HORIZONTAL_ALIGNMENT_CENTER
	b.add_theme_stylebox_override("normal", DccTheme.empty())
	## Radius 0 per §11, like everything else. Was 2.
	b.add_theme_stylebox_override("hover", DccTheme.flat(DccTheme.c("line_soft")))
	b.add_theme_stylebox_override("pressed", DccTheme.flat(DccTheme.c("accent_wash")))
	b.add_theme_color_override("icon_normal_color", DccTheme.c("text_dim"))
	b.add_theme_color_override("icon_hover_color", DccTheme.c("text_bright"))
	b.add_theme_color_override("icon_pressed_color", DccTheme.c("accent"))
	b.toggled.connect(func(on: bool): if on: on_armed.call())
	parent.add_child(b)
	return b

## The TOOLS block itself (§4.5: "every left dock opens with a TOOLS block:
## first the four global tools, then that domain's own"). `entries` is
## `[{glyph, label, id}, ...]`; arming calls `app.arm_tool(id)`. An entry may
## carry `modes` -- the domain modes it is shown in (WORLD's Biome & Terrain Paint is
## `["b"]`, Ruling L); only the top-bar strip reads it, the phone's dock copy
## is gated by `world_workspace.gd::_refresh_paint_tool_row()` instead.
##
## **Off the phone this draws nothing in the dock.** Owner, 2026-09-23: *"the
## tools should be in a horizontal toolbar that sits on top"* -- an owner
## decision, which outranks `04-left-dock.md` §2.4's dock placement
## (`ENV:316-327`). The entries are handed to `DccApp.set_domain_tools()` and
## drawn by `tool_strip()` at the left of the top tool bar, for whichever domain
## is active. The phone keeps the dock block: its own spec (`06-phone.md` §6.3)
## has no top bar, and that request was about the desktop shell.
static func tools_block(parent: Control, app, group: ButtonGroup,
		domain_entries: Array = []) -> void:
	if app != null and app.has_method("set_domain_tools"):
		## Ruling FL item 1: the phone registers too. Its palette is the ROW AT THE TOP OF THE DOMAIN SHEET
		## (`DccApp._sync_phone_tool_palette()`, drawn by `tool_palette_flow()` from this same registry), not a
		## second copy of the cells inside each workspace panel, so there is one definition of a domain's tools.
		app.set_domain_tools(String(parent.get("domain_id")), domain_entries)
		return
	var sec := section(parent, "Tools")
	sec.add_child(_tools_row(GLOBAL_TOOL_ENTRIES, app, group))
	if not domain_entries.is_empty():
		sec.add_child(_tools_row(domain_entries, app, group))
	parent.add_child(DccTheme.rule())

## Ruling FL item 1 (MS-3): the phone domain sheet's tool palette, one wrapping row of the tools every domain has
## (`GLOBAL_TOOL_ENTRIES` less the Pan legend, which names a gesture and arms nothing) then `domain_entries`
## (`DccApp._strip_entries()`, the registry the desktop palette bar reads). An `HFlowContainer`, as `_tools_row()`
## is, because `DccShell.phone_fit()` stacks a caption under each glyph and a row of them is wider than a phone.
## Each cell is `_tool_entry()`'s own button, so the sheet, the bar and the tool pins share the id meta, the
## `ButtonGroup` and the arm call; `phone_fit()` floors them at 44 dp when they enter the sheet.
static func tool_palette_flow(app, group: ButtonGroup, domain_entries: Array) -> HFlowContainer:
	var entries: Array = []
	for e in GLOBAL_TOOL_ENTRIES:
		if not (e as Dictionary).has("legend"):
			entries.append(e)
	entries.append_array(domain_entries)
	var row := _tools_row(entries, app, group) as HFlowContainer
	row.name = "DomToolFlow"
	return row

## `HFlowContainer`, not `HBoxContainer`, and only because of the phone: on a
## handset `DccShell.phone_fit()` puts each tool's *name* under its glyph
## (they are otherwise unlabelled marks, and touch has no hover to name them
## with), which makes a row several times wider than the four 30 px squares it
## was authored as. A `BoxContainer` handed more minimum width than it has does
## not clip -- it *overlaps*, so the last tool would sit on top of its
## neighbour rather than moving to a second line. Nothing changes on desktop:
## a flow container with room for every child lays it out identically.
static func _tools_row(entries: Array, app, group: ButtonGroup) -> Control:
	var row := HFlowContainer.new()
	row.add_theme_constant_override("h_separation", 2)
	row.add_theme_constant_override("v_separation", 2)
	for e in entries:
		_tool_entry(row, e, app, group)
	return row

## Where the tool palette is, for prose that sends a reader to it: the top
## palette bar off the phone, the dock's own TOOLS block on it (`tools_block()`).
static func tools_home() -> String:
	if DccTheme.is_phone():
		return "the TOOLS block at the top of this dock"
	return "the tool bar at the top of the window"

## The top palette bar's copy of the TOOLS block (`DccApp._install_tool_
## palette_bar()`): the four global cells, the canvas's divider (`ENV:323`,
## `width:1px;height:var(--tool);background:var(--div);margin:0 3px`), then the
## active domain's own tools, laid out as one `HBoxContainer` rather than
## `_tools_row()`'s `HFlowContainer` -- a flow container inside a bar's
## `HBoxContainer` reports its widest child as its minimum and wraps to a
## second line. `ENV:319`'s `gap:5px` between cells. Each button is lit from
## `app.armed_tool` as it is built, because the palette is rebuilt on every
## domain/mode change and a new button knows nothing of the last one's pressed
## state; `DccApp._sync_tool_strip()` keeps it lit between rebuilds.
static func tool_strip(parent: Control, app, group: ButtonGroup, domain_entries: Array) -> HBoxContainer:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 5)
	for e in GLOBAL_TOOL_ENTRIES:
		_tool_entry(row, e, app, group)
	if not domain_entries.is_empty():
		var div := ColorRect.new()
		div.color = DccTheme.c("line_soft")
		div.custom_minimum_size = Vector2(1, 30)
		div.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		var m := MarginContainer.new()
		m.add_theme_constant_override("margin_left", 3)
		m.add_theme_constant_override("margin_right", 3)
		m.add_child(div)
		row.add_child(m)
		for e in domain_entries:
			_tool_entry(row, e, app, group)
	for b in row.find_children("*", "Button", true, false):
		## A cell is the 30 px (tablet 44 px) SQUARE it is authored as, centred in the bar. Left to the
		## HBox default it was stretched to the bar's full height (30 x 39), so its highlight was a tall
		## rectangle, not a square around the icon (owner finding 2026-10-26).
		(b as Button).size_flags_vertical = Control.SIZE_SHRINK_CENTER
		if (b as Button).toggle_mode:
			(b as Button).set_pressed_no_signal(String(b.get_meta(TOOL_ID_META, "")) == String(app.armed_tool))
	parent.add_child(row)
	return row

## The tool id a palette button arms -- read back by `tool_strip()` and
## `DccApp._sync_tool_strip()` to light the armed one.
const TOOL_ID_META := "dcc_tool_id"

## Builds one palette entry in the TOOLS block: a legend row if `e` has
## `legend`, else a [`tool_button`] that arms `e["id"]` through `app.arm_tool`,
## tagged with [`TOOL_ID_META`] and a caption, plus its letter shortcut if the
## label advertises one. `app` is untyped (the `DccApp`).
static func _tool_entry(row: Control, e: Dictionary, app, group: ButtonGroup) -> void:
	if e.has("legend"):
		_tool_legend(row, String(e["glyph"]), String(e["label"]), String(e["legend"]))
		return
	var b := tool_button(row, e["glyph"], e["label"], group, func(): app.arm_tool(e["id"]))
	b.set_meta(TOOL_ID_META, String(e["id"]))
	## The TOOLS block is the one caller whose labels are short enough to
	## draw under a glyph. `world_workspace.gd`'s feature picker uses the
	## same widget with a whole hint sentence appended, in a 5-column
	## grid, so it gets the touch size and the border and no caption.
	b.set_meta(TOOL_CAPTION_META, tool_caption(String(e["label"])))
	## `GUI_GAP_REGISTER.md` IN-11. Every one of these labels has advertised
	## a letter since the TOOLS block was first built -- "Way (W)",
	## "Route (⇧R)", "Label (L)", "Biome & Terrain Paint (B)" -- and until now not one
	## of them was bound to anything: no `_unhandled_key_input` branch, no
	## `Shortcut`, nothing anywhere in `shell/` matched a bare letter. The
	## tooltip was the whole feature. That is exactly the fake control this
	## port's discipline exists to avoid, and it is a plausible half of the
	## owner's own "there is no way to draw a route" (2026-08-24).
	##
	## A `Shortcut` on the button rather than a key table on `app.gd`, for
	## one reason that is not style: `BaseButton::shortcut_input` fires only
	## when the button `is_visible_in_tree()` and is not disabled. Only the
	## active domain's tools are in the top bar (`DccApp._tool_strip()`; on a
	## phone, only the active domain's dock is visible), so `W`
	## arms Way exactly when CIVIL is showing and is inert in WORLD --
	## which is the rule we want and would otherwise have to re-derive by
	## hand. It also lands *after* GUI input, so a focused `LineEdit` eats
	## its own letters first and typing a settlement name never arms a tool.
	##
	## `shortcut_in_tooltip` off: the tooltip already spells the key in the
	## mockup's own notation (`⇧R`), and Godot would append a second,
	## differently-spelled copy ("Shift+R") under it.
	var sc := _tool_shortcut(String(e["label"]))
	if sc != null:
		b.shortcut = sc
		b.shortcut_in_tooltip = false

## The fourth global cell. `02-rail-and-domains.md` §4d and
## `01-frame-and-tokens.md` §3.6c both draw `pan` in the same four-square row
## as the three real tools and both say what it is: *"the pan button is
## permanently `bg:var(--ins)` / `col:var(--dis)` -- it is a legend, not a
## button"*. It arms nothing and joins no `ButtonGroup`, because panning is
## never armed: it is on the wheel, the middle drag and the pinch at all times,
## in every domain, whatever tool is live. Drawn here so the palette *says*
## that -- the desktop shell says it nowhere today (there is a pan mode on the
## touch navpad, `viewport_host.gd`, and no pan cell in any TOOLS block), which
## leaves "how do I pan?" answerable only by trying it.
##
## `disabled` is what makes it inert, and it is also what paints it: Godot uses
## the `disabled` stylebox and `icon_disabled_color`, which is exactly the
## `ins` ground / `dis` ink pair the spec asks for, in one state that no hover
## or press can move off. The tooltip carries the spec's own sentence, so the
## reason it cannot be armed is where a user meets it -- `menus.gd`'s rule for
## every other inert control in this shell.
##
## It still takes `TOOL_GLYPH_META`/`TOOL_CAPTION_META`: `DccShell.phone_fit()`
## re-rasterises every tool glyph from its name and captions it, and a legend
## that stayed a 15 px mark beside four captioned squares would read as a
## rendering fault rather than as the row's fourth member.
static func _tool_legend(parent: Control, glyph: String, caption: String, tip: String) -> Button:
	var b := Button.new()
	b.disabled = true
	b.focus_mode = Control.FOCUS_NONE
	b.tooltip_text = tip
	b.set_meta(TOOL_GLYPH_META, glyph)
	b.set_meta(TOOL_CAPTION_META, caption)
	var tb_size := DccTheme.role_px("btn_min_h") if DccTheme.is_tablet() else 30
	b.custom_minimum_size = Vector2(tb_size, tb_size)
	b.icon = DccIcons.get_icon(glyph, 15)
	b.expand_icon = false
	## Same as `tool_button()`: the default LEFT alignment drew the pan icon 7.5 px off centre.
	b.icon_alignment = HORIZONTAL_ALIGNMENT_CENTER
	b.add_theme_stylebox_override("disabled", DccTheme.flat(DccTheme.c("sunken")))
	b.add_theme_color_override("icon_disabled_color", DccTheme.c("text_ghost"))
	b.add_theme_color_override("font_disabled_color", DccTheme.c("text_ghost"))
	parent.add_child(b)
	return b

## `"Route (⇧R)"` -> a `Shortcut` for Shift+R; `"Inspect (V)"` -> plain V.
## Returns `null` for any label whose parenthetical is not a single A-Z letter
## with an optional `⇧`, so a caller that writes something else gets no
## shortcut rather than a wrong one.
static func _tool_shortcut(label_text: String) -> Shortcut:
	var open_i := label_text.find(" (")
	var close_i := label_text.rfind(")")
	if open_i < 0 or close_i <= open_i + 2:
		return null
	var body := label_text.substr(open_i + 2, close_i - open_i - 2)
	var shift := body.begins_with("⇧")
	if shift:
		body = body.substr(1)
	if body.length() != 1:
		return null
	var code := body.to_upper().unicode_at(0)
	if code < KEY_A or code > KEY_Z:
		return null
	var ev := InputEventKey.new()
	ev.keycode = code as Key
	ev.shift_pressed = shift
	var sc := Shortcut.new()
	sc.events = [ev]
	return sc

## `"Region select (R)"` -> `"Region select"`. The entry's `label` is written
## for a tooltip: it carries a keyboard shortcut, and the device that needs the
## caption is the one with no keyboard to press it on.
static func tool_caption(label_text: String) -> String:
	var s := label_text.split(" -- ")[0]
	var paren := s.find(" (")
	return (s.substr(0, paren) if paren > 0 else s).strip_edges()

## §4.5.1 -- present in every domain, identical everywhere. Four cells, and
## the fourth is not a tool: an entry carrying `legend` is drawn by
## `_tool_legend()` instead of `tool_button()` -- see there.
const GLOBAL_TOOL_ENTRIES: Array = [
	{"id": "inspect", "glyph": "tool_inspect", "label": "Inspect (V)"},
	{"id": "measure", "glyph": "tool_measure", "label": "Measure (M)"},
	{"id": "region", "glyph": "tool_region", "label": "Region select (R)"},
	{"id": "pan", "glyph": "tool_pan", "label": "Pan",
		"legend": "Pan / zoom — always available"},
]

## Prose that explains a rule rather than labelling a control. Kept narrow so a
## dock at its minimum width still wraps sensibly -- but narrow enough to fit
## *inside* that minimum, unlike the 240 (272 with margins) this used to carry
## against the right dock's own documented floor, `DccTheme.W_RIGHT_DOCK_MIN`
## (260, `right_dock.gd`'s many `note()` calls). `section()`'s own padding
## above takes 26 px off that floor (14 left + 12 right) and a `group()`
## nested inside one more section takes 10 more, leaving 223 px in the
## tightest real case (`right_dock.gd`'s Measure ▸ Actions, a note inside a
## group inside a section) -- so 190 keeps clearance for the right dock's
## ScrollContainer to grow a vertical scrollbar without re-opening the same
## fixed-floor-fights-the-dock bug PARITY_AUDIT.md's pass 2 (F8) found here,
## and 695821f fixed one call site up in `_field()`'s value labels.
static func note(parent: Control, text: String) -> Label:
	## `role_px("fs_prose")` on tablet -- a note is prose (`DccTheme.label()`,
	## no font override) like any other dock row, so it takes the same floor
	## `_row()`'s own label does. Resolved here rather than left to
	## `DccShell.tablet_fit()`'s walk for the same reason `DccTheme.header()`
	## now is: `right_dock.gd`'s `note()` calls sit in a dock that walk never
	## reaches.
	var fs := DccTheme.role_px("fs_prose") if DccTheme.is_tablet() else DccTheme.FS_MICRO
	var l := DccTheme.label(text, "text_ghost", fs)
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	l.custom_minimum_size.x = 190
	l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	parent.add_child(l)
	return l

## The mark a stage carries when something upstream changed. Non-destructive by
## default: editing a stage marks everything downstream stale rather than
## silently invalidating it.
##
## **No caller** (checked repo-wide 2026-09-01), on exactly the terms
## `stage_category()` above states for itself: this is the mark that row
## type carries, v3 replaced the numbered ten-stage list it belonged to, and
## the two are dead together rather than separately. Staleness is disclosed
## today by the status bar's own `stale` slot (`app.gd`'s
## `refresh_staleness()`), which is a different presentation of the same
## fact and does not use this. Same expiry as its row type: if nothing has
## claimed either by the time WORLD is next reworked, delete both then.
static func stale_mark(parent: Control) -> Label:
	var l := DccTheme.label("stale", "stale", DccTheme.FS_TINY)
	l.visible = false
	parent.add_child(l)
	return l

# ---------------------------------------------------------------------------
# The design canvas's *window* vocabulary
#
# `design/Cartalith DCC Shell.dc.html`'s workspace-window screens (`Asset
# library window 1920`, `Data manager window 1920`) draw exactly five controls,
# and none of them is a stock Godot widget:
#
#   chip         `padding:4px 9px; border:1px solid rgba(255,255,255,.16)`
#   segment      the narrower `padding:3px 8px` variant; one of a set is lit
#   well         a bordered text field, Plex Mono at 10-10.5 px
#   text button  borderless, ghost -- the grid header's batch verbs
#   band         a 28 px column header: ground, bottom hairline, padded row
#
# These were written as private statics in `asset_library_window.gd` during
# that window's 2026-08-20 rebuild, with the note *"built here rather than in
# `dcc_widgets.gd` because nothing else in the shell draws them yet; if a
# second window needs them, they move."* The Data manager rebuild is that
# second window, so they moved. `asset_library_window.gd` keeps its private
# names as one-line delegators, so none of its 74 call sites changed.
#
# The docks above use `section`/`group`/`row`; these are for a window's own
# chrome. Nothing here computes -- every one is presentation only.
# ---------------------------------------------------------------------------

## A bordered, filled `StyleBoxFlat` (`DccTheme.outline(border_token, bg_token)`) with `px` / `py` as the horizontal / vertical content margins. Presentation only; the shared form of `asset_library_window.gd`'s private delegator and the data manager's boxes.
static func box(border_token: String, bg_token: String, px: int, py: int) -> StyleBoxFlat:
	var sb := DccTheme.outline(border_token, bg_token)
	sb.content_margin_left = px
	sb.content_margin_right = px
	sb.content_margin_top = py
	sb.content_margin_bottom = py
	return sb

## The canvas's ubiquitous outline chip. `accent` swaps both border and text.
static func chip(parent: Control, text: String, on_press: Callable,
		accent: bool = false, px: int = 9, py: int = 4) -> Button:
	var b := Button.new()
	b.text = text
	b.focus_mode = Control.FOCUS_NONE
	b.add_theme_font_override("font", DccTheme.mono(0))
	b.add_theme_font_size_override("font_size", DccTheme.FS_SMALL)
	## `.16`, the control edge -- not `line` (`.10`), which is the *region*
	## hairline. The header block above quotes the canvas correctly
	## (`border:1px solid rgba(255,255,255,.16)`) and then the code used the
	## wrong token, so every chip in every window was drawn 6 points fainter
	## than the design and read as an outline that wasn't quite there.
	var token := "accent" if accent else "border"
	b.add_theme_color_override("font_color", DccTheme.c("accent") if accent else DccTheme.c("text"))
	b.add_theme_color_override("font_hover_color", DccTheme.c("text_bright"))
	b.add_theme_color_override("font_disabled_color", DccTheme.c("text_ghost"))
	var rest := box(token, "", px, py)
	b.add_theme_stylebox_override("normal", rest)
	b.add_theme_stylebox_override("pressed", rest)
	b.add_theme_stylebox_override("disabled", box("line_soft", "", px, py))
	b.add_theme_stylebox_override("hover",
		box(token, "accent_wash" if accent else "line_soft", px, py))
	if on_press.is_valid():
		b.pressed.connect(on_press)
	parent.add_child(b)
	return b

## The narrower `padding:3px 8px` chip -- the canvas's Scheme / Zoom range /
## CRS / Packaging rows, where one of a set is lit and the rest are quiet.
##
## §57's tier B: "mode chips (raise/lower/smooth)". `chip()` below is shared
## with dozens of call sites this pass does not own (window batch-action
## chips that have no artboard evidence they should grow), so the tier-B floor
## is applied here, one level up, where the caller has told us -- by calling
## `segment()` rather than `chip()` -- that this button *is* one of a lit set.
## `role_px("chip_min_h")` (`[0, 34]`) and `chip_pad_x`/`chip_pad_y`
## (`[9, 16]`/`[3, 9]`) are the pair §57 measured for exactly this control.
static func segment(parent: Control, text: String, on_press: Callable, pad_x: int = -1) -> Button:
	var seg_tablet := DccTheme.is_tablet()
	var px := pad_x if pad_x >= 0 else (DccTheme.role_px("chip_pad_x") if seg_tablet else 8)
	var py := DccTheme.role_px("chip_pad_y") if seg_tablet else 3
	var b := chip(parent, text, on_press, false, px, py)
	b.add_theme_font_size_override("font_size",
		DccTheme.role_px("fs_readout") if seg_tablet else DccTheme.FS_TINY)
	b.add_theme_color_override("font_color", DccTheme.c("text_dim"))
	if seg_tablet:
		b.custom_minimum_size.y = DccTheme.role_px("chip_min_h")
	return b

## A lit segment has to survive being `disabled` -- Godot resolves the
## `disabled` stylebox and `font_disabled_color` ahead of the `normal` pair, so
## a lit-but-disabled segment (the Data manager draws several: the one real
## scheme among three impossible ones) would otherwise be painted exactly like
## the impossible ones.
## **Padding matches `segment()`'s own tablet figure, not a bare `8, 3`.**
## `add_theme_stylebox_override` *replaces* the box `segment()` built, so
## calling this afterward (the normal pattern -- every real caller does) used
## to silently put the desktop padding back on a tablet chip, leaving the
## height floor `segment()` set the only surviving part of the fix.
static func set_segment_on(b: Button, on: bool, pad_x: int = -1) -> void:
	var token := "accent" if on else "border"
	var fg := DccTheme.c("accent") if on else DccTheme.c("text_dim")
	var seg_px := pad_x if pad_x >= 0 else (DccTheme.role_px("chip_pad_x") if DccTheme.is_tablet() else 8)
	var seg_py := DccTheme.role_px("chip_pad_y") if DccTheme.is_tablet() else 3
	## **A lit segment carries the accent wash behind its border.** `Cartalith
	## Paint Toolbar.dc.html`'s `Sculpt raise 1920` draws the armed feature as
	## `border:1px solid #e0a34a;color:#e0a34a;background:rgba(224,163,74,.10)`
	## and every unlit sibling as `border:1px solid rgba(255,255,255,.16)` with
	## no fill. The border and the ink were already right; the wash was missing,
	## which is why "which one is armed" read as a hairline colour change on a
	## row of eight identical chips. Not a filled surface -- see
	## `set_mode_segment_on()` below for the one segment that is.
	##
	## **The wash is `accent_wash_2` (.16), not `accent_wash` (.09), since
	## 2026-09-06.** The `.10` quoted above is real and is the *older* Paint
	## Toolbar canvas; the newer `design/dcc-environment-2026-08-31/Cartalith
	## DCC Environment.dc.html` separates the two weights and spends them on two
	## different jobs, which is the whole reason `accent_wash_2` exists:
	##
	## - `var(--wash2)` -- **36 uses, every one a segment or toggle on-state**:
	##   `ldSwABg`/`ldSwBBg`, `measSegBg`/`measPathBg`, `terrAddBg`/`terrSubBg`,
	##   `bpEraseBg`/`bpLandBg`, `layersBtnBg`, `bakeBg`, `waySnapBg`, and the
	##   `X===id?'var(--wash2)'` chip rows (tool, ramp, shape, op, fall,
	##   anchor, iconFam, sizeMode, interp, cls, kind, tlSpeed, inspFilter).
	## - `var(--wash)` -- **13 uses, every one a hover or a list-row
	##   selection**: the two `style-hover="background:var(--wash)"` menu rows,
	##   `ca.sel===l.id`, `cv.sel===i`, `i===sc.sel`, `sel===i`, `bp.value===v`,
	##   `s.domain===id` (the domain cell, "merely current"), `finBg`.
	##
	## Counted with `grep -o "[A-Za-z_]*:[^,;{}]\{0,90\}var(--wash2)"` and its
	## `--wash` twin over that file. So this was never a choice between two
	## alphas for one token: the shell had both tokens and was spending the
	## row-selection one on the segment class. `accent_wash` keeps .09 and keeps
	## its own consumers -- menu highlight, `active_row()`, the selected-row
	## fills in the asset library and data manager, the chart fills.
	##
	## The owner's ruling names the token outright (`LARGE_ITEM_RULINGS.md` §6
	## and §7, hedge retired 2026-09-06): *"Resolved to the WASHED treatment --
	## `accent_wash_2` fill, `accent` ink, border"*, with the 0.16 move filed as
	## outstanding work precisely because it re-bases every call site here.
	##
	## **Measured before it was moved**, because the row that scheduled it asked
	## for that rather than for an opinion -- `_washstep_probe.gd`, windowed,
	## both palettes, real chips on their real grounds. The .09 -> .16 step is
	## **14-16 / 255** on the worst channel, against **19-26 / 255** for the
	## whole ground-to-lit signal this design already ships as legible. It is
	## roughly three quarters of the entire on/off cue, not a rounding step.
	var wash := "accent_wash_2" if on else ""
	for sb_name in ["normal", "pressed", "disabled"]:
		b.add_theme_stylebox_override(sb_name, box(token, wash, seg_px, seg_py))
	b.add_theme_color_override("font_color", fg)
	b.add_theme_color_override("font_disabled_color",
		fg if on else DccTheme.c("text_ghost"))

## The tool bar's three **mode** segments -- SCULPT / PAINT / MEASURE -- and
## nothing else.
##
## `GUI_GAP_REGISTER.md` §48 (DS-02) removed every filled amber slab in the
## shell after finding that a search of `DCC shell 1920` for
## `background:#e0a34a` returns slider fills and one selected layer row, and
## that is still true of that artboard. The **Paint Toolbar** canvas is a later
## artboard of a component that one does not draw, and it fills exactly one
## thing: `padding:5px 12px;border:1px solid #e0a34a;color:#141617;
## background:#e0a34a;letter-spacing:.12em` on the active mode. Reversed
## paper-coloured type on accent is §11's own rule for a filled accent surface,
## so this is the design's grammar rather than an exception to it.
##
## Kept as its own call, not a flag on `set_segment_on()`, so the fill cannot
## spread back to the 141 call sites DS-02 cleared.
static func set_mode_segment_on(b: Button, on: bool) -> void:
	if not on:
		set_segment_on(b, false)
		return
	var seg_px := DccTheme.role_px("chip_pad_x") if DccTheme.is_tablet() else 8
	var seg_py := DccTheme.role_px("chip_pad_y") if DccTheme.is_tablet() else 3
	var filled := box("accent", "accent", seg_px, seg_py)
	for sb_name in ["normal", "pressed", "disabled", "hover"]:
		b.add_theme_stylebox_override(sb_name, filled)
	## See `accent_ink`'s own comment in `dcc_theme.gd`: this was `c("bg")`
	## until the 2026-08-31 re-base, i.e. #0d0e0f ink on an #e0a34a fill.
	b.add_theme_color_override("font_color", DccTheme.c("accent_ink"))
	b.add_theme_color_override("font_hover_color", DccTheme.c("accent_ink"))
	b.add_theme_color_override("font_disabled_color", DccTheme.c("accent_ink"))

## The phone form of `action()`: `design/Cartalith Android Phone.dc.html`'s
## `height:48px;border-radius:24px`, primary filled `#e0a34a` with `#141617`
## type, secondary the same box outlined at `rgba(255,255,255,.16)`, both
## `font:500 11px 'IBM Plex Mono';letter-spacing:.16em` in upper case.
##
## Called from `DccShell.phone_fit()` and nowhere else, so a desktop or tablet
## build never sees a rounded button and the 141 call sites `GUI_GAP_REGISTER.md`
## §48 (DS-02) cleared of accent fills stay cleared -- the fill here is the
## phone canvas's own, on the phone only.
##
## `px` is `phone_fit()`'s unit: what one authored pixel is worth in this
## subtree's space. Everything below is authored in 412 dp and multiplied by it.
static func phone_pill(b: Button, unit: float) -> void:
	var primary: bool = bool(b.get_meta(ACTION_META, false))
	var h := int(round(DccTheme.H_PHONE_PILL * unit))
	var r := int(round(DccTheme.H_PHONE_PILL * 0.5 * unit))
	var pad_x := int(round(16.0 * unit))
	b.custom_minimum_size.y = maxf(b.custom_minimum_size.y, float(h))
	b.text = b.text.to_upper()
	b.add_theme_font_override("font", DccTheme.mono(maxi(1, int(round(2.0 * unit))), true))
	b.add_theme_font_size_override("font_size", maxi(1, int(round(11.0 * unit))))
	var rest := DccTheme.pill(primary, r, pad_x, 0)
	var lit := DccTheme.pill(primary, r, pad_x, 0)
	if primary:
		lit.bg_color = DccTheme.c("accent_hover")
	else:
		lit.bg_color = DccTheme.c("line_soft")
	b.add_theme_stylebox_override("normal", rest)
	## Ruling IN item 4: a disabled primary is the desktop's grey (`button_box`'s "disabled": `sunken`, ghost ink), not
	## the amber fill it shared with "normal" (a read-only note's Save looked pressable on the phone). A secondary stays
	## outlined: it has no fill to give away.
	var off := rest
	if primary:
		off = DccTheme.pill(true, r, pad_x, 0)
		off.bg_color = DccTheme.c("sunken")
	b.add_theme_stylebox_override("disabled", off)
	for sb_name in ["hover", "pressed"]:
		b.add_theme_stylebox_override(sb_name, lit)
	b.add_theme_stylebox_override("focus", DccTheme.empty())
	## Reversed paper ink on the filled pill -- `c("accent_ink")` since the
	## 2026-08-31 re-base, and `c("bg")` before it, which was the literal
	## `#141617` before *that*. Each step is the same correction taken one
	## notch further: a theme switch has to repaint it, AND it has to be a
	## colour chosen to sit on amber rather than one that happens to be dark.
	## `#c8cbcd` on the outlined one, unchanged.
	var fg := DccTheme.c("accent_ink") if primary else DccTheme.c("text")
	b.add_theme_color_override("font_color", fg)
	b.add_theme_color_override("font_hover_color", fg)
	b.add_theme_color_override("font_pressed_color", fg)
	b.add_theme_color_override("font_disabled_color", DccTheme.c("text_ghost"))

## The phone form of a `slider()` track: `height:3px` with a `22x22` round
## accent thumb in a `32px` row.
##
## The dock's slider deliberately has **no grabber** -- §11's "a 2 px rule, the
## travelled part in accent, and no grabber", which is right for a pointer and
## is what `_style_slider()` builds. The 412 phone canvas draws a thumb on every
## slider it has, in the position the value is at, because a finger has no
## cursor to tell it where the handle is. Rasterised as a circle rather than
## taken from Godot's stock grabber, which is a fixed bitmap this shell cannot
## recolour for the light palette -- the same reason `phone_menu.gd` builds its
## switch out of two rounded styleboxes.
static func phone_slider(s: HSlider, unit: float) -> void:
	var thumb := maxi(4, int(round(DccTheme.PHONE_SLIDER_THUMB * unit)))
	var track := maxi(1, int(round(DccTheme.PHONE_SLIDER_TRACK * unit)))
	s.custom_minimum_size.y = maxf(s.custom_minimum_size.y,
		float(maxi(thumb, int(round(DccTheme.PHONE_SLIDER_ROW * unit)))))
	var bar := StyleBoxFlat.new()
	bar.bg_color = DccTheme.c("line")
	bar.content_margin_top = track / 2
	bar.content_margin_bottom = track - track / 2
	s.add_theme_stylebox_override("slider", bar)
	var filled := StyleBoxFlat.new()
	filled.bg_color = DccTheme.c("accent")
	s.add_theme_stylebox_override("grabber_area", filled)
	s.add_theme_stylebox_override("grabber_area_highlight", filled)
	var tex := _round_dot(thumb, DccTheme.c("accent"))
	s.add_theme_icon_override("grabber", tex)
	s.add_theme_icon_override("grabber_highlight", tex)
	s.add_theme_icon_override("grabber_disabled", _round_dot(thumb, DccTheme.c("text_ghost")))
	s.add_theme_constant_override("center_grabber", 1)

# -- The touch-gesture arbiter every scrolling slider needs ---------------------

## **A drag that starts on a slider belongs to the axis it is actually moving
## along, and until this class existed the slider took it either way.**
##
## Found on glass on the first swipe of a verification pass: Ocean depth went
## `0.60` -> `0.14` in one vertical gesture, stage 03 was marked stale, and
## nothing on screen said so.
##
## Two mechanisms combine, and the first is the one that surprises:
##
## 1. **Godot's `Slider` writes the value on touch-DOWN, not on drag.**
##    `Slider::gui_input` calls `set_as_ratio()` from the press position and
##    only then arms its grab, so the jump had already happened before there
##    was any motion to classify. Withholding the press is therefore
##    load-bearing here, not a refinement of the drag handling -- classifying
##    the drag alone would have left the touch-down jump exactly as it was.
## 2. A slider inside a scroller is picked `MOUSE_FILTER_STOP`, which is
##    correct for the horizontal drag and wrong for the vertical one -- and the
##    44 dp touch floor widened the band that consumes it from 32 dp to 44 dp.
##    A floor is a hit area, and a bigger hit area catches more than you meant,
##    so raising it obliged this. **The answer is not to shrink the row back
##    under the floor**: that trades a silent data change for a control a
##    finger cannot hit, and both are defects.
##
## The rule is Android's own: hold the gesture until it has travelled `slop`,
## then give it to whichever axis it travelled furthest along. Vertical scrolls
## and **never touches `value`**; horizontal writes exactly as before; a tap
## that never resolves keeps Godot's own jump-to-the-tap, applied at release
## once it is known to be a tap rather than before it is known to be anything.
##
## **This class lived inside `world_workspace.gd` until 2026-09-07 and covered
## two construction sites.** It was moved here because a live census of the
## phone tree at 1080x2340 (`_rangeswipe_probe.gd --census-only`) counted **247
## `Range` nodes, of which 245 are writable and sit inside a live vertical
## scroller -- and exactly 3 of those 245 arbitrated the gesture**, the three
## sliders of the phone GENERATE column (deleted by Ruling EH item 1; the dock sheet now has the same
## arbitration through `touch_slider()`). The other **242** are `DccWidgets.slider()` rows in the left-dock
## sheet (214), `DccWidgets.number()` spin boxes in the journey planner's form
## (12), and 16 more across four phone-presented windows. A defect class this
## broad cannot be closed at a construction site, so `touch_slider()` below is
## the attachment point and `DccShell.phone_fit()` is the walk that calls it.
##
## `_gui_input` is the seam that makes withholding possible.
## `Control::_call_gui_input` runs the script's `_gui_input` **before** the C++
## `Slider::gui_input`, and `accept_event()` aborts the rest of that chain --
## so this subclass can decide whether the slider it is attached to ever sees
## the event. Every pointer event it recognises is accepted, and `_apply_x()`
## below is what stands in for the suppressed built-in.
##
## The scroll is driven by writing the ancestor `ScrollContainer.scroll_vertical`
## rather than by letting the event propagate up, and that follows from the
## same withholding: `ScrollContainer`'s touch drag arms on the
## `InputEventScreenTouch` press, which by classification time has been
## swallowed, so forwarding only the later drags would scroll nothing. The cost
## is stated rather than hidden -- a fling that **begins on a slider** does not
## carry inertia. Every other pixel of the sheet still does.
##
## `_family` exists because `project.godot` leaves
## `input_devices/pointing/emulate_mouse_from_touch` at its default `true`
## (checked 2026-09-07; the file's own comment says so), so one finger delivers
## `InputEventScreenTouch`/`ScreenDrag` **and** an emulated
## `InputEventMouseButton`/`MouseMotion`. Latching to the family that opened
## the gesture is what stops every delta being counted twice.
##
## **Three gates decide whether this class does anything at all**, and each one
## exists because broadening the population from 3 sliders to 242 made it a
## question the two-site version never had to answer:
##
## * `editable == false` -> stock behaviour. Four surfaces disable a slider
##   (`cartography_workspace.gd:2632`, `civilization_workspace.gd:4589`,
##   `world_workspace.gd:1471` and `:1555`, plus `dcc_shell.gd`'s simulate
##   strip), and the original class checked nothing -- so attaching it broadly
##   without this would have made a *disabled* slider writable by a drag.
## * no vertical-scrolling ancestor -> stock behaviour. There is nothing to
##   arbitrate against, so a vertical drag should still mean "move this
##   slider". The phone's simulate-strip slider and one asset-library slider
##   are in exactly that position (census: `scroller=none`), and they keep
##   Godot's own handling untouched.
## * a non-left mouse button, or a wheel -> stock behaviour, as before.
class PgSlider extends HSlider:
	## Android's own `ViewConfiguration.getScaledTouchSlop()` is 8 dp, in the
	## pixels the surface lays out in.
	##
	## **Deliberately carries no default, and `PgField.slop` lost the identical
	## one in the same change.** Every way in supplies it: `touch_slider()`
	## below takes it as a required argument, and the three `PgSlider.new()` sites
	## -- all three in the phone GENERATE column's `_pg_*` builders, deleted by Ruling EH item 1 --
	## each assigned `_pg_px(8)` on the line after the constructor. So a declared
	## `:= 8.0` was never reached by anything, and read as coverage it did not
	## give: mutated to `400.0` AND to `0.0` it left `_rangeswipe_probe.gd`
	## green both ways, and `PgField`'s left `_gestclass_probe.gd` green both
	## ways (measured 2026-09-07, four runs).
	##
	## **What replaces it is an assertion, not a quieter fallback**, because
	## `8.0` was the wrong kind of safety net -- it would have absorbed a
	## construction site that forgot, and reported nothing.
	## `_gestclass_probe.gd::_slop_walk()` walks the live phone tree and
	## requires every attached `PgSlider` and `PgField` to carry `slop >= 1.0`,
	## so a site that forgets now fails a probe. The cost of the removal is
	## stated rather than hidden: an unset `slop` is `0.0`, which is stock
	## first-pixel classification, which is the defect this class exists to
	## close -- that is exactly what `_slop_walk()` is looking for.
	##
	## **The two arrangements were measured against each other**, because
	## "the default hides a forgetful site" is a claim and not an argument.
	## Deleting `touch_slider()`'s own `s.set("slop", ...)` line -- one
	## construction path that forgets -- fails the walk with 218 of 239
	## unconfigured. Re-running that IDENTICAL mutation with `:= 8.0` put back
	## passes, `fail=0`, with the walk reporting `8.00=235`: every phone slider
	## silently arbitrating at 8 unscaled px instead of the 21 it was fitted
	## for, and nothing on screen or in any probe saying so.
	##
	## **Pinned from below as well as above.** `_rangeswipe_probe.gd`'s
	## `_jitter()` leg swipes vertically with the sideways wobble a real thumb
	## makes in its first three samples; at `slop = 0` that wobble is the whole
	## gesture the classifier sees, so the first pixel picks the horizontal axis
	## and the parameter is written. A pure-vertical swipe cannot see that --
	## which is why `_nwsize_probe.gd`'s five checks all survive `slop = 0`.
	var slop: float

	var _scroller: ScrollContainer
	var _looked := false
	var _family := 0            ## 0 idle, 1 touch, 2 mouse.
	var _verdict := 0           ## 0 undecided, 1 slider, -1 scroller.
	var _origin := Vector2.ZERO ## Press point, scroll-compensated (see `_track`).
	var _origin_scroll := 0
	var _press_value := 0.0
	var _started := false       ## Whether `drag_started` has been emitted.

	## Swipe-versus-drag arbitration for a slider inside a vertical scroller:
	## watches press/move/release (touch and left mouse) and decides after `slop`
	## pixels whether the gesture is a horizontal slider drag (verdict 1) or a
	## vertical scroll handed to the scroller (verdict -1); a tap jumps the
	## value. Events it does not own are returned unaccepted so Godot's stock
	## `Slider` handling runs. Must never write a disabled slider.
	func _gui_input(event: InputEvent) -> void:
		## A slider with nothing to scroll has no second axis to lose the gesture to.
		## Returning WITHOUT `accept_event()` is what hands the event back to
		## `Slider::gui_input` unchanged -- this line is the difference between
		## "arbitrate" and "replace".
		if _scroll() == null:
			return
		## A DISABLED slider (`editable` off: the Asset library's greyed Anchor row) is not
		## ours to write, but it is still a `STOP` control, and left to the base class it
		## swallowed every drag that began on it (2026-11-12, `_flingscroll_probe.gd`: 0 px).
		## It takes the gesture as a pure scroll: the verdict below is forced to "scroller" and
		## the value is never written. `inert` is read per event, so a slider enabled later is
		## arbitrated again with no re-attach.
		var inert := not editable
		var family := 0
		var kind := 0           ## 1 press, 2 move, 3 release.
		var pos := Vector2.ZERO
		if event is InputEventScreenTouch:
			family = 1
			kind = 1 if (event as InputEventScreenTouch).pressed else 3
			pos = (event as InputEventScreenTouch).position
		elif event is InputEventScreenDrag:
			family = 1
			kind = 2
			pos = (event as InputEventScreenDrag).position
		elif event is InputEventMouseButton:
			var mb := event as InputEventMouseButton
			## Wheel, and every other button, stay the base class's business --
			## returning without accepting lets `Slider::gui_input` run.
			if mb.button_index != MOUSE_BUTTON_LEFT:
				return
			family = 2
			kind = 1 if mb.pressed else 3
			pos = mb.position
		elif event is InputEventMouseMotion:
			var mm := event as InputEventMouseMotion
			if (mm.button_mask & MOUSE_BUTTON_MASK_LEFT) == 0:
				return
			family = 2
			kind = 2
			pos = mm.position
		else:
			return
		accept_event()
		if _family != 0 and family != _family:
			return              ## The emulated twin of the gesture in progress.
		if kind == 1:
			_family = family
			_verdict = 0
			_started = false
			_press_value = value
			_origin_scroll = _scroll_now()
			_origin = _track(pos)
			return
		if _family == 0:
			return              ## A drag or a release with no press of ours.
		var d := _track(pos) - _origin
		if kind == 2:
			if _verdict == 0:
				if maxf(absf(d.x), absf(d.y)) < slop:
					return
				_verdict = -1 if (inert or absf(d.y) > absf(d.x)) else 1
				if _verdict > 0:
					_begin_drag()
			if _verdict > 0:
				_apply_x(pos.x)
			elif _scroll() != null:
				_scroller.scroll_vertical = _origin_scroll - int(round(d.y))
			return
		if _verdict == 0 and not inert:
			_begin_drag()
			_apply_x(pos.x)     ## A tap: Godot's own jump-to-the-tap, deferred.
		## Only a gesture that actually moved the value announces itself.
		## the retired phone column's `_pg_range_field()` and `_pg_sculpt_slider()` both wrote the engine
		## from `drag_ended`, and `_pg_after_param_write()` marked the stage
		## stale off the same signal -- so a scroll, and a tap that lands on the
		## value the slider already held, now write nothing and mark nothing.
		##
		## **Deliberately unbalanced against `drag_started`.** Godot's own
		## `Slider` pairs the two on every press/release; here a horizontal drag
		## that lands back on the value it started from emits `drag_started` and
		## no `drag_ended`. That is the cheaper of two wrong answers: the only
		## `drag_started` consumer in the shell is
		## `civilization_workspace.gd::_lm_drag_start()`, which sets a flag the
		## next `drag_started` overwrites, while a spurious `drag_ended` would
		## re-post the parameter and mark a generation stage stale -- the exact
		## defect this class exists to prevent.
		if _verdict >= 0 and not is_equal_approx(value, _press_value):
			drag_ended.emit(true)
		_family = 0
		_verdict = 0
		_started = false

	## `Slider::gui_input` emits `drag_started` when it arms its grab, and this
	## class suppresses that press -- so the signal has to be re-emitted at the
	## moment the gesture is *known* to belong to the slider.
	## `civilization_workspace.gd:4590` connects it to record whether a landmark
	## cap drag began from the `off` stop, and without this that row's
	## "drag up from off resumes at 40" would silently stop working.
	func _begin_drag() -> void:
		if not _started:
			_started = true
			drag_started.emit()

	## `Slider::gui_input`'s own arithmetic, since this class is what replaces
	## it: the grabber's width is dead travel, half of it at each end.
	func _apply_x(x: float) -> void:
		var g := 0.0
		var tex: Texture2D = get_theme_icon("grabber")
		if tex != null:
			g = float(tex.get_width())
		var area := size.x - g
		if area <= 0.0:
			return
		set_as_ratio(clampf((x - g * 0.5) / area, 0.0, 1.0))

	## The finger's position in a frame that does not move when the scroller
	## does. `event.position` is local to this control, and this control slides
	## up the screen as the scroll it is driving advances -- so a delta taken
	## from raw local coordinates feeds itself and the list runs away under the
	## finger. Subtracting the scroll offset cancels exactly that term: the
	## control's global y is `C - scroll` for a constant `C`, so `pos.y - scroll`
	## is `finger_y - C` and the difference of two of them is pure finger travel.
	##
	## **Both axes, not just y.** The two `_pg_*` sliders this class was written
	## for sit in a scroller whose horizontal axis is `DISABLED`, so x needed no
	## treatment there; the phone tool sheet's own `ScrollContainer`
	## (`dcc_shell.gd`, `horizontal_scroll_mode = SCROLL_MODE_AUTO`) is not that
	## scroller, and neither is every window this now attaches to.
	func _track(pos: Vector2) -> Vector2:
		var sc := _scroll()
		if sc == null:
			return pos
		return Vector2(pos.x - float(sc.scroll_horizontal),
			pos.y - float(sc.scroll_vertical))

	## Resolved on first use rather than in `_ready()`, so it cannot depend on
	## whether this node was parented before or after its own ancestors were.
	## The lookup itself is `DccWidgets.vertical_scroller_above()` -- shared
	## with `touch_release_button()` below, because two gesture fixes that
	## disagree about what counts as "a scroller above me" is exactly the drift
	## this file keeps finding.
	func _scroll() -> ScrollContainer:
		if not _looked:
			_looked = true
			_scroller = DccWidgets.vertical_scroller_above(self)
		return _scroller

	## Current vertical scroll offset of the arbitrated scroller, or 0 if there
	## is none; used to compensate positions in `_track()`.
	func _scroll_now() -> int:
		return _scroll().scroll_vertical if _scroll() != null else 0

## Give an already-built slider the arbitration above.
##
## Returns whether it was attached, so a walk can count what it changed rather
## than assert that it walked. **Skipped for a slider that already carries a
## script** -- `PgSlider` itself, or any other subclass a surface deliberately
## gave it -- because `set_script()` would silently replace whatever that was.
##
## `set_script()` rather than constructing a `PgSlider` at each factory: the 242
## hazardous sliders the census found are built by seven different files, four
## of which no single lane owns, and `DccShell.phone_fit()` already walks every
## one of them. Attaching after construction also leaves every theme override,
## `custom_minimum_size` and signal connection exactly as its builder left them
## -- `set_script` replaces the script instance, not the object.
##
## `slop_px` is a distance TRAVELLED, in whatever pixels the surface lays out
## in, so it scales with `phone_fit()`'s own `unit` and is not floored at a tap
## target the way a hit area is.
static func touch_slider(s: HSlider, slop_px: float) -> bool:
	if s == null or s.get_script() != null:
		return false
	s.set_script(PgSlider)
	s.set("slop", maxf(1.0, slop_px))
	return true

## **The nearest ancestor `ScrollContainer` that actually scrolls vertically**,
## or `null`. Not merely the nearest one: a `ScrollContainer` with
## `vertical_scroll_mode` DISABLED has no vertical gesture to claim, and
## treating it as one would take a vertical drag away from a control and give
## it nowhere to go.
##
## Shared by `PgSlider._scroll()` and `touch_release_button()` below -- the one
## question both fixes ask, asked once. `_gestclass_probe.gd` and
## `_rangeswipe_probe.gd` each restate it independently, deliberately, so a
## census does not depend on the code under test to describe itself.
static func vertical_scroller_above(n: Node) -> ScrollContainer:
	var p: Node = n.get_parent()
	while p != null:
		if p is ScrollContainer and (p as ScrollContainer).vertical_scroll_mode \
				!= ScrollContainer.SCROLL_MODE_DISABLED:
			return p as ScrollContainer
		p = p.get_parent()
	return null

## **A dropdown opens its popup on touch-DOWN, and on a phone that means a
## vertical swipe that happens to begin on one opens the popup instead of
## scrolling -- and then the same gesture picks an item out of it.**
##
## Measured 2026-09-07 with `_gestclass_probe.gd` at 1080x2340, before this
## function existed: a jittered vertical swipe starting on a left-dock
## `DccWidgets.choice()` row took `sel=7 -> sel=3` with the sheet not moving a
## pixel, and the same swipe on the New World card's Archetype dropdown left
## its six-item popup standing open. It is the §1.14 slider defect one class
## over -- silent, not merely annoying -- and the main loop found it on glass
## on exactly the surface that must be scrolled to reach CREATE WORLD.
##
## **No second gesture arbiter, and that is the point.** `PgSlider` exists
## because `Slider` has no say in when it acts: `Slider::gui_input` calls
## `set_as_ratio()` from the press and `MOUSE_FILTER_PASS` does not stop it,
## since a `PASS` control is still picked and still runs its own handler. A
## `BaseButton` is not in that position -- **`action_mode` is the engine's own
## supported way to say "act on release"** -- so the fix here is a property and
## a mouse filter, not a subclass. Reusing `PgSlider`'s classification would
## have meant a second arbiter that can drift from the first, and would have
## cost the native fling, which this does not.
##
## Both halves are needed and neither is sufficient:
##
## * `ACTION_MODE_BUTTON_RELEASE` stops the popup opening under the finger, so
##   there is a gesture left to classify at all.
## * `MOUSE_FILTER_PASS` lets the press reach the `ScrollContainer` above, so
##   it arms its own touch drag -- and past the deadzone that scroll posts
##   `NOTIFICATION_SCROLL_BEGIN`, which is what cancels the button's pending
##   press. That cooperation is stock Godot and is already load-bearing here
##   for every plain `Button` in the left sheet (PH-05).
##
## **The in-tree control that proves the shape**: `CheckBox` is already
## `action_mode == ACTION_MODE_BUTTON_RELEASE` and already `PASS`, and the same
## probe leg measures a jittered vertical swipe starting on one leaving
## `button_pressed` alone, scrolling the sheet `222 -> 1020`, and a tap at the
## identical point still toggling it. That is this combination, measured, on
## this build, on a control nobody had to change.
##
## **Two gates**, both carried over from `PgSlider`'s own widening:
##
## * (retired 2026-11-12, see the function body: "already RELEASE -> nothing to
##   do" left a RELEASE button's `STOP` mouse filter, which swallows the drag.)
## * no vertical-scrolling ancestor -> stock behaviour. There is nothing to
##   arbitrate against, so a press-to-open dropdown should keep opening on
##   press.
##
##   **This gate is load-bearing and it is NOT what leaves the menu bar
##   alone** -- that attribution was written here and is wrong. Measured
##   2026-09-07: **0 of the 7 `MenuButton`s carry `_phone_fitted`**, so
##   `phone_fit()` never walks the menu bar and this function is never called
##   on one; inverting the gate leaves all seven stock anyway. What the gate
##   actually protects is `asset_library_window.gd`'s `scroller=none`
##   dropdown, which the inverted mutation wrongly converts. The `scroller=none`
##   census row for the `MenuButton`s is true and was doing no work in the
##   argument -- two facts standing next to each other read as cause and
##   effect.
##
## **Pinned from both directions**, 2026-09-07, by a Python harness that
## replaces exact literals here, restores in a `finally` and hashes the file
## before and after (`SAME`, no residue):
##
## | mutation | `_gestclass_probe` at 1080x2340 |
## |---|---|
## | shipped | GREEN, census hazard 4 |
## | `action_mode` back to `..._PRESS` | 4 FAIL, hazard 22 -- the whole defect |
## | `mouse_filter` back to `STOP` | 2 FAIL, hazard 4 -- the value is safe and **the sheet still does not scroll** |
## | the scroller gate inverted (`!= null`) | 4 FAIL, hazard 22 |
##
## The middle row is the one worth reading: it is why both writes are here.
##
## Returns whether it changed anything, so a walk can count what it converted.
static func touch_release_button(b: BaseButton) -> bool:
	if b == null or vertical_scroller_above(b) == null:
		return false
	## **2026-11-12: the first gate ("already RELEASE -> nothing to do") is gone.** A plain `Button` is RELEASE
	## already AND `STOP`, and a `STOP` control ends a touch drag before the scroller above ever sees it:
	## `_flingscroll_probe.gd` measured a tablet window's inspector `Button` (RELEASE, STOP) at 0 px of scroll on
	## 4.7.2, and 110 px once it was `PASS`. So the two writes are independent: the action mode only where it is
	## still PRESS, the mouse filter wherever it is still STOP. (`ColorPickerButton`, which the note above left
	## unmeasured, is `STOP` too and is covered by the same rule.)
	var changed := false
	if b.action_mode != BaseButton.ACTION_MODE_BUTTON_RELEASE:
		b.action_mode = BaseButton.ACTION_MODE_BUTTON_RELEASE
		changed = true
	if b.mouse_filter == Control.MOUSE_FILTER_STOP:
		b.mouse_filter = Control.MOUSE_FILTER_PASS
		changed = true
	return changed

## **A text field is the third member of the touch-DOWN family, and neither of
## the two fixes above reaches it.** Measured by a verifier on the New World
## card: a jittered vertical swipe on the **Seed** field gives scroll `0 -> 0`
## with its internal `SpinBoxLineEdit` focused, while the label column at the
## same `y` scrolls `0 -> 62`. On Android that focus raises the soft keyboard
## over the sheet the swipe was trying to scroll.
##
## **`action_mode` is not the switch and neither is `mouse_filter`, and both
## were measured rather than reasoned about.** A `LineEdit` is not a
## `BaseButton`, so it has no `action_mode` at all; and the census rows that
## matter most -- `SpinBoxLineEdit` in `AcceptDialog`, `new_world_dialog.gd`
## and `asset_library_window.gd` -- are **already `MOUSE_FILTER_PASS` and still
## eat the swipe**. A five-way table on a stock `LineEdit` in a live
## `ScrollContainer`, 4.7.1, one jittered vertical swipe each, each field
## scrolled into view first so the push is known to pick it:
##
## | configuration | scroll | focused by the swipe |
## |---|---|---|
## | stock | no | **yes** -- the defect |
## | `accept_event()` in `_gui_input` | no | **yes** |
## | `mouse_filter = PASS` alone | no | **yes** |
## | `focus_mode = FOCUS_NONE` | no | no |
## | `FOCUS_NONE` + this class driving the scroll | **yes** (200 -> 400) | no |
##
## Row two is the one that decides the design. **`accept_event()` cannot stop
## the focus**, because `Viewport::_gui_input_event` grabs focus for the
## control under a left press *before* it calls `_gui_call_input` -- so the
## grab has already happened by the time any `_gui_input` runs, script or C++.
## `focus_mode` is what the viewport reads there, so `focus_mode` is the lever.
## Row three is why `MOUSE_FILTER_PASS` is not: `LineEdit::gui_input` calls
## `accept_event()` on every left press (the engine's own comment says it is
## handled "even when the LineEdit is not editable"), and `PASS` forwards only
## what a control does **not** accept -- which is exactly why the `PASS`
## `SpinBoxLineEdit` rows in the census are as stuck as the `STOP` ones.
##
## So this class is `PgSlider`'s shape with a different lever: it withholds the
## press, classifies the gesture after `slop`, drives the ancestor
## `ScrollContainer` itself on a vertical, and takes focus only once the
## gesture is known to be a tap. `focus_mode` is parked at `FOCUS_NONE` between
## gestures and restored for exactly as long as the field is focused.
##
## **Two costs, stated rather than hidden**, both the same shape as
## `PgSlider`'s lost fling:
##
## * **A tap puts the caret at the end of the text, not under the finger.**
##   The press that would have positioned it is the press this class swallows,
##   and 4.7.1 exposes no pixel-to-column call to put it back
##   (`ClassDB.class_get_method_list("LineEdit")` has `set_caret_column` and
##   `get_scroll_offset` and nothing between them). End-of-text is the
##   non-destructive choice: it is where a keyboard-focused field already puts
##   it, and typing appends rather than overwrites. A field that asks for
##   `select_all_on_focus` keeps that instead -- `grab_focus()` does it and
##   this leaves the selection alone.
## * **Drag-to-select inside the field is not available on the phone.** A
##   horizontal verdict resolves to a tap rather than to a selection drag,
##   because the press it would have started was withheld.
##
## **Gated on a vertical-scrolling ancestor, and that gate is load-bearing
## here in a way it is not for the two fixes above**: `focus_mode` is written
## at attach time, so a field with nothing to arbitrate against must not be
## attached at all -- parking `FOCUS_NONE` on it would leave a field that
## cannot be focused by anything. `touch_focus_field()` below is where that is
## checked. The `scroller=none` text fields the census counts (the phone root,
## `open_project_dialog.gd`, `travel_library_window.gd`,
## `world_data_window.gd`, `layers_popover.gd`, one in
## `asset_library_window.gd`, and 47 engine-internal ones) are left stock.
##
## **`editable` is deliberately NOT a gate**, and that is a difference from
## `PgSlider` rather than an oversight. There the harm is writing a disabled
## control's value; here the harm is eating the scroll, which a read-only field
## does exactly as much as an editable one -- and a read-only field raises no
## keyboard, so converting it is strictly an improvement. The two `live=false`
## `LineEdit`s the census finds in an `AcceptDialog` are in that position.
class PgField extends LineEdit:
	## Android's `ViewConfiguration.getScaledTouchSlop()`, in the pixels the
	## surface lays out in. Set by `touch_focus_field()`, which is the only way
	## a field becomes a `PgField` and which takes the value as a required
	## argument -- so **this carries no default either**. It was removed in the
	## same change as `PgSlider.slop`'s and for the same reason, which is the
	## point: house style had the identical dead default in both classes, and
	## fixing one would have left the next reader believing the other was
	## deliberate. A declared `:= 8.0` here was unreachable -- mutated to
	## `400.0` and to `0.0` it left `_gestclass_probe.gd` green both ways
	## (2026-09-07). `_slop_walk()` in that probe is what asserts it now; read
	## `PgSlider.slop` for why an assertion beats a fallback here.
	var slop: float
	## `focus_mode` as the field's builder left it, restored for the duration
	## of a focus and parked at `FOCUS_NONE` again on `focus_exited`.
	var stock_focus := Control.FOCUS_ALL

	var _scroller: ScrollContainer
	var _looked := false
	var _family := 0            ## 0 idle, 1 touch, 2 mouse. See `PgSlider`.
	var _verdict := 0           ## 0 undecided, 1 field, -1 scroller.
	var _origin := Vector2.ZERO
	var _origin_scroll := 0

	## Same press/slop/verdict arbitration as `PgSlider._gui_input`, for a
	## `LineEdit`: `focus_mode` is parked at NONE so a swipe scrolls instead of
	## raising the keyboard, and only a tap (or a horizontal resolve) is replayed
	## as focus via `_take_focus()`. Keys and IME are never touched.
	func _gui_input(event: InputEvent) -> void:
		## Nothing to arbitrate against -> hand the event back untouched. The
		## attacher refuses this case, so reaching it means the tree changed
		## under us; stock behaviour is the safe answer either way.
		if _scroll() == null:
			return
		var family := 0
		var kind := 0           ## 1 press, 2 move, 3 release.
		var pos := Vector2.ZERO
		if event is InputEventScreenTouch:
			family = 1
			kind = 1 if (event as InputEventScreenTouch).pressed else 3
			pos = (event as InputEventScreenTouch).position
		elif event is InputEventScreenDrag:
			family = 1
			kind = 2
			pos = (event as InputEventScreenDrag).position
		elif event is InputEventMouseButton:
			var mb := event as InputEventMouseButton
			## Right-click is the context menu and the wheel is the wheel;
			## returning without accepting lets `LineEdit::gui_input` have them.
			if mb.button_index != MOUSE_BUTTON_LEFT:
				return
			family = 2
			kind = 1 if mb.pressed else 3
			pos = mb.position
		elif event is InputEventMouseMotion:
			var mm := event as InputEventMouseMotion
			if (mm.button_mask & MOUSE_BUTTON_MASK_LEFT) == 0:
				return
			family = 2
			kind = 2
			pos = mm.position
		else:
			## Keys, IME and everything else stay the base class's business --
			## a focused field must still type.
			return
		accept_event()
		if _family != 0 and family != _family:
			return              ## The emulated twin of the gesture in progress.
		if kind == 1:
			_family = family
			_verdict = 0
			_origin_scroll = _scroll_now()
			_origin = _track(pos)
			return
		if _family == 0:
			return
		var d := _track(pos) - _origin
		if kind == 2:
			if _verdict == 0:
				if maxf(absf(d.x), absf(d.y)) < slop:
					return
				_verdict = -1 if absf(d.y) > absf(d.x) else 1
			if _verdict < 0:
				_scroller.scroll_vertical = _origin_scroll - int(round(d.y))
			return
		## A tap, or a horizontal that resolved to the field: this is the
		## deferred half of the press that was withheld.
		if _verdict >= 0:
			_take_focus()
		_family = 0
		_verdict = 0

	## Restores the field's real `focus_mode`, focuses it and puts the caret at
	## the end (unless `select_all_on_focus` already selected). The deferred
	## half of a tap whose press was withheld.
	func _take_focus() -> void:
		if stock_focus == Control.FOCUS_NONE:
			return              ## Its builder did not want it focusable.
		focus_mode = stock_focus
		grab_focus()
		## `grab_focus()` runs `select_all_on_focus` itself; overwriting the
		## caret afterwards would silently undo it.
		if not select_all_on_focus:
			caret_column = text.length()

	## Park `focus_mode` again the moment the field stops being focused, so the
	## next swipe that begins on it is arbitrated rather than focused. Connected
	## by `touch_focus_field()`, because `set_script()` on a node already in the
	## tree does not re-run `_ready()`.
	func _relock() -> void:
		focus_mode = Control.FOCUS_NONE

	## Identical to `PgSlider._track()` and for the identical reason: this
	## control slides up the screen as the scroll it is driving advances, so a
	## delta taken from raw local coordinates feeds itself.
	func _track(pos: Vector2) -> Vector2:
		var sc := _scroll()
		if sc == null:
			return pos
		return Vector2(pos.x - float(sc.scroll_horizontal),
			pos.y - float(sc.scroll_vertical))

	## Lazily finds the nearest vertical `ScrollContainer` above (shared with
	## the other gesture fixes via `DccWidgets.vertical_scroller_above`) and
	## caches the answer, including a null one.
	func _scroll() -> ScrollContainer:
		if not _looked:
			_looked = true
			_scroller = DccWidgets.vertical_scroller_above(self)
		return _scroller

	## Current vertical scroll offset of the arbitrated scroller, or 0 if there
	## is none; used to compensate positions in `_track()`.
	func _scroll_now() -> int:
		return _scroll().scroll_vertical if _scroll() != null else 0

## Give an already-built text field the arbitration above.
##
## Returns whether it was attached, so a walk can count what it changed.
## Skipped for a field that already carries a script, exactly as
## `touch_slider()` is, because `set_script()` would replace it.
##
## **The scroller is checked HERE and not lazily**, which is the one place this
## differs from `touch_slider()`. `PgSlider` can defer the question to its
## first event because everything it does happens inside `_gui_input`; this
## class writes `focus_mode` at attach time, and a field parked at
## `FOCUS_NONE` with no scroller to arbitrate against would simply be a field
## that can no longer be focused.
##
## `SpinBox`'s field is an **internal** child, so `DccShell.phone_fit()`'s
## `get_children()` walk never reaches it -- the `SpinBox` call site passes
## `get_line_edit()` explicitly. **12 of the 16 hazardous fields at boot**
## are in that position -- 20 of 24 at maximum, with a world loaded. This
## said "12 of 34"; **no state produces 34**. That figure was 16 plus the
## 18 hidden `PopupMenu` incremental-search fields, which are unreachable
## by any gesture and which this same change taught the census to report
## separately rather than count.
static func touch_focus_field(le: LineEdit, slop_px: float) -> bool:
	if le == null or le.get_script() != null:
		return false
	if vertical_scroller_above(le) == null:
		return false
	var stock: int = le.focus_mode
	le.set_script(PgField)
	le.set("slop", maxf(1.0, slop_px))
	le.set("stock_focus", stock)
	le.focus_mode = Control.FOCUS_NONE
	if not le.focus_exited.is_connected(Callable(le, "_relock")):
		le.focus_exited.connect(Callable(le, "_relock"))
	return true

## **A `SpinBox`'s own arrow strip steps its value on touch-DOWN, so a swipe
## that begins on it edits a number instead of scrolling the dialog.**
##
## Measured 2026-10-05 on 4.7.1 (`_rangeswipe_probe.gd::_spinbox_leg`, 1080x2340,
## `--force-touch`): a tap on the strip took the New World seed `4.0 -> 3.0` and a
## jittered vertical swipe took it to `1.0`, with the sheet not moving. It is the
## `PgSlider` defect one class over, and as silent: nothing announces that a
## number changed.
##
## `PgField` already covers the SpinBox's **text field** (`touch_focus_field()` is
## called on `get_line_edit()`). What it cannot reach is the strip to the
## field's right, which `SpinBox::gui_input` handles itself -- a press there
## steps by `custom_arrow_step` (else `step`), up when `y < height/2` and
## down otherwise (measured 2026-10-05: taps at 15/30 % of the height step
## up, 50/70/85 % step down, at every x in the strip), grabs the field's focus,
## auto-repeats while held and drags the value with the pointer. Measured
## geometry at the 1080-wide phone scale: 80x44 box, 62 px field, ~18 px strip.
##
## So this class is `PgSlider`'s shape with a different lever: it **withholds
## the press**, classifies the gesture after `slop` of travel, drives the
## ancestor `ScrollContainer` itself on a vertical, and applies **one step at
## release** only when the gesture never left its slop circle. Everything is
## decided from the scroll-compensated position (`_track`), for the reason
## `PgSlider._track` gives.
##
## **Costs, stated rather than hidden** (the same shape as `PgSlider`'s lost
## fling):
## * **No auto-repeat on hold, no drag-to-adjust, on touch.** A held arrow
##   steps once, at release. Large changes are made by typing into the field.
## * **A horizontal verdict is discarded**: a sideways swipe over an 18 px strip
##   has no meaning, and stepping on it would be the defect again.
## * **A tap steps without raising the keyboard.** Stock grabs the field's
##   focus on an arrow press; with `PgField` parking `focus_mode` at NONE that
##   call only warns, and a stepper tap should not pop an IME anyway.
## * `Ctrl`/`Shift` step multipliers are not applied -- there is no modifier on
##   a finger.
##
## **Three gates, each handing the event back to stock by returning WITHOUT
## `accept_event()`**: `editable == false` (a disabled box must not be written),
## no vertical-scrolling ancestor (nothing to arbitrate against -- a vertical
## drag keeps its stock meaning), and any non-left mouse button or wheel (stock
## wheel stepping is a desktop behaviour this must not remove). A press that
## lands on the text-field half is also left alone, although in practice the
## field child takes those events first.
##
## **Only attached by `DccShell.phone_fit()` / `tablet_arbitrate`**, so on the
## desktop shell SpinBoxes remain stock (the desktop mouse leg of
## `_rangeswipe_probe.gd` pins that: click steps, wheel steps, typing works).
class PgSpin extends SpinBox:
	## Distance TRAVELLED, in the surface's own pixels, before a gesture counts
	## as a drag. Required by `touch_spinbox()`; **carries no default on
	## purpose**, for the reason `PgSlider.slop` states -- `_slop_walk()` in
	## `_gestclass_probe.gd` asserts every attached `PgSpin` has `slop >= 1.0`.
	var slop: float

	var _scroller: ScrollContainer
	var _looked := false
	var _family := 0            ## 0 idle, 1 touch, 2 mouse. See `PgSlider`.
	var _verdict := 0           ## 0 undecided, 1 horizontal (discarded), -1 scroller.
	var _origin := Vector2.ZERO ## Press point, scroll-compensated.
	var _origin_scroll := 0
	var _press_up := false      ## The press landed in the upper half -> step up.

	## Arbitration for a `SpinBox` inside a vertical scroller: a swipe that
	## starts on the arrow strip scrolls the container; only a tap that never
	## leaves its slop circle steps the value (up in the strip's upper half, down
	## in the lower, by `custom_arrow_step` or `step`). Presses off the strip and
	## wheel/right-click are left to stock handling.
	func _gui_input(event: InputEvent) -> void:
		if not editable or _scroll() == null:
			return
		var family := 0
		var kind := 0           ## 1 press, 2 move, 3 release.
		var pos := Vector2.ZERO
		if event is InputEventScreenTouch:
			family = 1
			kind = 1 if (event as InputEventScreenTouch).pressed else 3
			pos = (event as InputEventScreenTouch).position
		elif event is InputEventScreenDrag:
			family = 1
			kind = 2
			pos = (event as InputEventScreenDrag).position
		elif event is InputEventMouseButton:
			var mb := event as InputEventMouseButton
			if mb.button_index != MOUSE_BUTTON_LEFT:
				return          ## Wheel and right-click stay stock.
			family = 2
			kind = 1 if mb.pressed else 3
			pos = mb.position
		elif event is InputEventMouseMotion:
			var mm := event as InputEventMouseMotion
			if (mm.button_mask & MOUSE_BUTTON_MASK_LEFT) == 0:
				return          ## Hover highlight stays stock.
			family = 2
			kind = 2
			pos = mm.position
		else:
			return
		## A press that is not on the strip is not ours to arbitrate (the field
		## child normally takes it before it gets here).
		if kind == 1 and _family == 0 and not _on_strip(pos):
			return
		if _family == 0 and kind != 1:
			return              ## A drag or release with no press of ours.
		accept_event()
		if _family != 0 and family != _family:
			return              ## The emulated twin of the gesture in progress.
		if kind == 1:
			_family = family
			_verdict = 0
			_press_up = pos.y < size.y * 0.5
			_origin_scroll = _scroll_now()
			_origin = _track(pos)
			return
		var d := _track(pos) - _origin
		if kind == 2:
			if _verdict == 0:
				if maxf(absf(d.x), absf(d.y)) < slop:
					return
				_verdict = -1 if absf(d.y) > absf(d.x) else 1
			if _verdict < 0 and _scroll() != null:
				_scroller.scroll_vertical = _origin_scroll - int(round(d.y))
			return
		## Release. Only a gesture that never left its slop circle is a tap.
		if _verdict == 0:
			var amount := custom_arrow_step if custom_arrow_step > 0.0 else step
			value = value + (amount if _press_up else -amount)
		_family = 0
		_verdict = 0

	## Whether `pos` (local) is right of the text field, i.e. on the arrow strip.
	func _on_strip(pos: Vector2) -> bool:
		var le := get_line_edit()
		if le == null:
			return true
		return pos.x >= le.get_rect().end.x

	## Identical to `PgSlider._track()`: this control slides as the scroll it
	## drives advances, so raw local deltas would feed themselves.
	func _track(pos: Vector2) -> Vector2:
		var sc := _scroll()
		if sc == null:
			return pos
		return Vector2(pos.x - float(sc.scroll_horizontal),
			pos.y - float(sc.scroll_vertical))

	## Lazily finds the nearest vertical `ScrollContainer` above (shared with
	## the other gesture fixes via `DccWidgets.vertical_scroller_above`) and
	## caches the answer, including a null one.
	func _scroll() -> ScrollContainer:
		if not _looked:
			_looked = true
			_scroller = DccWidgets.vertical_scroller_above(self)
		return _scroller

	## Current vertical scroll offset of the arbitrated scroller, or 0 if there
	## is none; used to compensate positions in `_track()`.
	func _scroll_now() -> int:
		return _scroll().scroll_vertical if _scroll() != null else 0

## Give an already-built `SpinBox` the arbitration above.
##
## Returns whether it was attached. Skipped for a box that already carries a
## script (`set_script()` would replace it) and for one with no vertical
## scrolling ancestor -- the same attach-time gate `touch_focus_field()` uses,
## so a box with nothing to arbitrate against stays entirely stock (the
## lazily-evaluated gate inside `PgSpin` is a second line, for a tree that
## changes afterwards). `slop_px` is a distance travelled and scales with
## `phone_fit()`'s `unit`; floored at 1 so `_slop_walk()`'s assertion cannot
## be satisfied by an unset value.
static func touch_spinbox(sb: SpinBox, slop_px: float) -> bool:
	if sb == null or sb.get_script() != null:
		return false
	if vertical_scroller_above(sb) == null:
		return false
	sb.set_script(PgSpin)
	sb.set("slop", maxf(1.0, slop_px))
	return true

## # Central touch scroll (Ruling BK annotated; `OUTSTANDING_WORK.md` "Central touch-scroll fix")
##
## **The one mechanism behind the rest of the touch-scroll fixes**, kept here
## beside `PgSlider`/`touch_release_button()` so the three gesture families
## (value controls, buttons, and now scrollers/lists/popups) live in one file.
## `DccShell._touch_arbitrate()` is the single call site, so the phone's docks and
## windows (`phone_fit()`) and the tablet's docks (`tablet_arbitrate()`) both get
## it and a desktop pointer never does.
##
## **What the engine does, measured on 4.7.2 in `_phonescroll_probe.gd`
## (`ANDROID_BUILD_SCOPE.md` 3.13):** a touch drag is delivered to the control
## under the finger and bubbles to its parent only while that control's
## `mouse_filter` is not STOP, so every STOP control under a `ScrollContainer`
## ends the gesture and the scroller never arms. `RichTextLabel` and `Tree`
## scroll themselves by touch; `ItemList` and `TextEdit` do not; `PopupMenu`
## activates an item on `InputEventScreenTouch` (touch-DOWN) and has no drag
## scroll. Three tools answer that:
##
## * `touch_passive()` -- a passive STOP node (card, colour rect, text image)
##   becomes PASS so the drag reaches the scroller. Gated on "no `gui_input`
##   listener and no script": a node that handles input on purpose keeps STOP.
## * `TouchScroll` on an `ItemList`/`TextEdit` -- the control scrolls itself
##   first, then hands the remainder to the nearest vertical `ScrollContainer`
##   above it, because the engine gives it no touch scroll at all.
## * `TouchScroll` on a `PopupMenu` -- swallows the touch events (the
##   touch-DOWN activation) and scrolls the popup's own scroller; a tap still
##   selects on release through the emulated mouse press/release, which
##   `project.godot` leaves on (`emulate_mouse_from_touch`).
##
## * **Fling (inertia), one law for every proxied control.** On release the
##   proxy reads the finger's speed over the last `FLING_WINDOW` and keeps the
##   content moving, slowing at `FLING_DECEL` -- the figure the stock
##   `ScrollContainer` uses, so a proxied list and a stock one coast alike. It
##   lives here, in the shared helper, and is not a per-list feature; a press
##   stops it.
## * **An EDITABLE `TextEdit` scrolls by touch too, and keeps its caret.** The
##   emulated mouse press places the caret and starts a selection drag; a drag
##   that crosses the slop is therefore undone: the caret, the selection and the
##   focus the box had at the press are restored, and the emulated mouse motion
##   that follows is swallowed (`_edit_before`, `_edit_scroll_began`). A tap or a
##   long-press that never crosses the slop is stock handling untouched.
##
## **Stated costs, not hidden:** a touch drag cannot extend a text selection in an
## editable box (a drag IS the scroll; select with a double tap, the handles or
## the keyboard), an `ItemList` still selects the row under the first press (its
## own mouse handling runs after this proxy and cannot be vetoed from a signal;
## a press that only stops a fling selects it too).
##
## The slop is Android's `ViewConfiguration.getScaledTouchSlop()` = 8 dp, the
## same figure `PgSlider.slop` carries; the caller passes it in the pixels the
## surface lays out in, scaled by `phone_fit()`'s `unit`.
class TouchScroll extends RefCounted:
	## The list, text box or popup being scrolled.
	var target: Object
	## Distance the finger must travel before the gesture counts as a scroll.
	var slop := 8.0
	## True from the gesture crossing `slop` until the next press.
	var scrolling := false
	var _down := false
	var _last_y := 0.0
	var _origin := Vector2.ZERO
	var _anc: ScrollContainer
	var _anc_f := 0.0
	var _te_f := 0.0

	## Deceleration after the finger lifts, in px/s^2 of the target's own units. 1000 is the figure Godot's stock
	## `ScrollContainer` subtracts from its kinetic speed each second (`scene/gui/scroll_container.cpp`,
	## `val -= 1000 * delta`; recalled, not read from a source tree here) -- so the claim that stands is the measured
	## one: `_flingscroll_probe.gd` coasts a stock container and a proxied list with the same stroke and compares the
	## distances. One consistent fling, not one tuned per list (owner, 2026-11-12).
	const FLING_DECEL := 1000.0
	## Only the last part of the stroke counts for the release speed: the finger's speed at the lift, not the
	## stroke's average. 100 ms is the horizon of Android's `VelocityTracker` (recalled; a labelled judgement).
	const FLING_WINDOW := 0.1
	## Android's `ViewConfiguration` minimum and maximum fling velocity, 50 and 8000 dp/s (recalled; labelled). The
	## proxy's `slop` is 8 dp in the caller's pixels, so `slop / 8` is one dp -- no second density source.
	const FLING_MIN_DP := 50.0
	const FLING_MAX_DP := 8000.0
	## Whether this engine's `PopupMenu` follows a finger drag by itself (4.8 on). Read once: the engine cannot change.
	static var POPUP_SCROLLS_ITSELF: bool = int(Engine.get_version_info()["hex"]) >= 0x040800

	## Recent drag samples of the current stroke: Vector2(seconds, y in the caller's pixels).
	var _samples: Array = []
	## Whether a fling is running, its signed content speed (px/s, positive = further down), the time of its last tick
	## and the distance not yet applied (a popup and the scroller above take whole pixels, so the rest waits).
	var _flinging := false
	var _fling_v := 0.0
	var _fling_last := 0.0
	var _fling_pending := 0.0
	## What the coast itself last left in the target and in the scroller above (whole px for the scroller, the target's own
	## unit for the target), and whether each was set. If either differs at the next frame, someone else is scrolling
	## that scroller (another finger on a sibling, the wheel, a layout change) and the coast ends rather than fight them.
	var _seen_anc := 0
	var _seen_anc_set := false
	var _seen_own := 0.0
	var _seen_own_set := false
	## The caret, selection and focus an editable `TextEdit` had BEFORE the press that began the current gesture.
	## Empty when none was taken. Taken from whichever of the touch press and the emulated mouse press arrives
	## first, because the box's own mouse handling runs after this signal and moves the caret.
	var _snap := {}
	## When the text box last gained focus (`_now()` seconds). The engine sends a touch's mouse twin first and gives the
	## box focus before any `gui_input`, so on a press `has_focus()` is already true; a focus younger than 50 ms (the
	## window in which one touch's two presses count as one) came from that press (2026-12-15).
	var _focus_t := -1.0

	## `focus_entered` of a proxied `TextEdit` (`touch_list`): stamps `_focus_t`, nothing else.
	func _note_focus() -> void:
		_focus_t = _now()

	## How long a finger must rest on a control that carries `DccWidgets.LIFT_META` before it is picked up for a
	## drag-and-drop. Android's `ViewConfiguration.getLongPressTimeout()` default, 400 ms (recalled, labelled); it sits
	## beside the shell's own holds (`DccShell.DOMAIN_HOLD_MS` 380, `PHONE_UNDO_HOLD_SEC` 0.45) rather than reusing one,
	## because `DccWidgets` is loaded before `DccShell` and cannot name its constants (owner, 2026-11-12).
	const LIFT_HOLD_SEC := 0.4
	## The look of a lifted control until the drag ends: dimmed, so the tile left behind reads as "picked up" while the
	## drag chip travels with the finger. A labelled judgement, not a measurement.
	const LIFT_DIM := Color(1.0, 1.0, 1.0, 0.45)
	## Run once, on the main thread, the moment a hold completes and a drag starts (the shell sets a haptic pulse here).
	## Empty when none was set -- the lift is silent, never an error.
	var on_lift: Callable
	## True from a completed hold until the next press: the gesture is a drag-and-drop, so it neither scrolls nor counts
	## as a tap (`DccWidgets.is_tap`).
	var lifted := false
	## Bumped by every press and release; a hold timer acts only if its own number is still current. (A gesture that
	## becomes a scroll needs no bump: `_lift_if_held` refuses on `scrolling`.)
	var _hold_gen := 0

	static func _now() -> float:
		return float(Time.get_ticks_usec()) / 1000000.0

	## Gui-input entry point for an `ItemList`/`TextEdit` (connected to `gui_input`).
	func on_control_input(ev: InputEvent) -> void:
		var c := target as Control
		if c == null:
			return
		var te := c as TextEdit
		var editing := te != null and te.editable
		if editing:
			_edit_before(te, ev)
		var was := scrolling
		_feed(ev, c.get_global_transform_with_canvas())
		if editing and scrolling and not was:
			_edit_scroll_began(te)

	## EDITABLE `TextEdit`, before the box's own handling of `ev`. Takes the caret/selection/focus snapshot on a press
	## (a second press event of the same touch, within 50 ms, keeps the first), and swallows the emulated mouse motion
	## of a gesture that has become a scroll: left in, it would extend a selection and pull the view back to the caret
	## after every step. `accept_event()` here is honoured because the `gui_input` signal is emitted before the
	## control's own handler (`Control::_call_gui_input`); `_flingscroll_probe.gd` measures it.
	func _edit_before(te: TextEdit, ev: InputEvent) -> void:
		var pressed := false
		if ev is InputEventScreenTouch:
			pressed = (ev as InputEventScreenTouch).pressed
		elif ev is InputEventMouseButton:
			var mb := ev as InputEventMouseButton
			pressed = mb.pressed and mb.button_index == MOUSE_BUTTON_LEFT
		if pressed:
			var now := _now()
			if _snap.is_empty() or now - float(_snap["t"]) > 0.05:
				_snap = {"t": now, "line": te.get_caret_line(), "col": te.get_caret_column(),
					"sel": te.has_selection(), "oline": te.get_selection_origin_line(),
					"ocol": te.get_selection_origin_column(), "focus": te.has_focus() and now - _focus_t > 0.05}
		elif scrolling and _down and ev is InputEventMouseMotion:
			te.accept_event()

	## EDITABLE `TextEdit`, the moment a gesture crosses the slop: puts back what the press changed (the caret under the
	## finger, a selection a few pixels of drag had started, focus and so the keyboard) so a scroll leaves the box as it
	## was. Only the first caret is kept; a multi-caret box is a desktop feature. Writes the scroll position last,
	## because `select()` may move the view.
	func _edit_scroll_began(te: TextEdit) -> void:
		if _snap.is_empty():
			return
		if bool(_snap["sel"]):
			te.select(int(_snap["oline"]), int(_snap["ocol"]), int(_snap["line"]), int(_snap["col"]))
		else:
			te.deselect()
		te.set_caret_line(int(_snap["line"]), false)
		te.set_caret_column(int(_snap["col"]), false)
		if not bool(_snap["focus"]) and te.has_focus():
			te.release_focus()
		te.scroll_vertical = _te_f

	## `window_input` entry point for a `PopupMenu`. The events are only OBSERVED, and
	## three ways of vetoing the pick were measured on 4.7.2 before this one:
	## `set_input_as_handled()` here (a 12-step drag still picked a row: the viewport
	## clears the flag as it starts routing the event itself), a mouse filter of
	## IGNORE on the popup's item surface (`PopupMenuItems`; it still picked), and
	## swallowing the emulated mouse events (same). What works is the popup's own
	## rule that a DISABLED item cannot be activated: when the gesture becomes a
	## scroll every enabled item is disabled, with `font_disabled_color` set to the
	## enabled colour so nothing shows, and the items are given back 80 ms after the
	## finger lifts -- past both release events -- or at the next press. A tap never
	## crosses the slop, so it selects on release exactly as before.
	func on_popup_input(ev: InputEvent) -> void:
		var pm := target as PopupMenu
		if pm == null:
			return
		if ev is InputEventScreenTouch and (ev as InputEventScreenTouch).pressed:
			_restore_items(pm)
		if ev is InputEventScreenTouch or ev is InputEventScreenDrag:
			var was := scrolling
			_feed(ev, Transform2D.IDENTITY)
			if scrolling and not was:
				_veto_items(pm)
			if ev is InputEventScreenTouch and not (ev as InputEventScreenTouch).pressed and not _vetoed.is_empty():
				pm.get_tree().create_timer(0.08).timeout.connect(_restore_items.bind(pm))

	## Item indices this proxy disabled for the current scroll, and the colour override it set.
	var _vetoed: Array = []

	## Disables every enabled, non-separator item without changing how it looks.
	func _veto_items(pm: PopupMenu) -> void:
		if not _vetoed.is_empty():
			return
		pm.add_theme_color_override("font_disabled_color", pm.get_theme_color("font_color"))
		for i in pm.item_count:
			if not pm.is_item_disabled(i) and not pm.is_item_separator(i):
				pm.set_item_disabled(i, true)
				_vetoed.append(i)

	## Gives the items back; a no-op when nothing is vetoed, safe if the popup was freed.
	func _restore_items(pm: PopupMenu) -> void:
		if _vetoed.is_empty() or not is_instance_valid(pm):
			return
		for i in _vetoed:
			if i < pm.item_count:
				pm.set_item_disabled(i, false)
		_vetoed.clear()
		pm.remove_theme_color_override("font_disabled_color")

	## Feeds one touch event to the scroll gesture. A press stops any fling, starts tracking and arms the lift hold; a
	## drag past the slop becomes a scroll that moves the content with the finger and keeps the last 16 samples for the
	## fling; a release ends the tracking and starts a fling if it had scrolled. While a control is lifted the engine
	## owns the drag, so the list does not scroll.
	func _feed(ev: InputEvent, xf: Transform2D) -> void:
		if ev is InputEventScreenTouch:
			var t := ev as InputEventScreenTouch
			if t.pressed:
				_stop_fling()
				_samples.clear()
				_down = true
				scrolling = false
				lifted = false
				_hold_gen += 1
				_arm_lift()
				_origin = xf * t.position
				_last_y = _origin.y
				_anc = null
				if target is Control:
					_anc = DccWidgets.vertical_scroller_above(target as Node)
				_anc_f = float(_anc.scroll_vertical) if _anc != null else 0.0
				if target is TextEdit:
					_te_f = (target as TextEdit).scroll_vertical
			else:
				## `scrolling` stays set until the next press so the popup path can
				## still swallow the emulated mouse release that follows.
				var was_down := _down
				_down = false
				_hold_gen += 1
				if was_down and scrolling:
					_begin_fling()
		elif ev is InputEventScreenDrag and _down:
			if lifted:
				return        ## A lifted control is being dragged by the engine; the list must not also scroll.
			var p := xf * (ev as InputEventScreenDrag).position
			if not scrolling:
				if p.distance_to(_origin) < slop:
					return
				scrolling = true
				_last_y = p.y
			var dy := p.y - _last_y      ## > 0: finger moved down, content follows.
			_last_y = p.y
			_samples.append(Vector2(_now(), p.y))
			if _samples.size() > 16:
				_samples.pop_front()
			## Godot 4.8's `PopupMenu` scrolls its own list under a finger (godotengine PR 123576); scrolling it here as
			## well moved a dropdown at nearly twice the finger (2026-12-15: 380 px for 200). The engine gives it no
			## fling, so the coast, the samples above and the veto stay this proxy's on both versions.
			if not (target is PopupMenu and POPUP_SCROLLS_ITSELF):
				_scroll_by(-dy)

	## Starts the hold timer for a control that can be lifted. Nothing is armed for a target without `LIFT_META`.
	func _arm_lift() -> void:
		var c := target as Control
		if c == null or not c.has_meta(DccWidgets.LIFT_META) or not c.is_inside_tree():
			return
		var gen := _hold_gen
		c.get_tree().create_timer(LIFT_HOLD_SEC).timeout.connect(_lift_if_held.bind(gen))

	## The hold timer's end: lifts only if this is still the same press, the finger is still down and has not scrolled.
	func _lift_if_held(gen: int) -> void:
		if gen != _hold_gen or not _down or scrolling or lifted:
			return
		var c := target as Control
		if c == null or not is_instance_valid(c) or not c.is_visible_in_tree():
			return
		var maker = c.get_meta(DccWidgets.LIFT_META)
		if not (maker is Callable) or not (maker as Callable).is_valid():
			return
		var payload: Dictionary = (maker as Callable).call()
		## `{}` means "nothing to carry" (an empty slot): the hold does nothing and the gesture stays a tap.
		if payload.is_empty() or not payload.has("data") or not payload.has("preview"):
			return
		lifted = true
		var before := c.modulate
		c.modulate = before * LIFT_DIM
		if on_lift.is_valid():
			on_lift.call()
		c.force_drag(payload["data"], payload["preview"])
		_watch_drop(c, before)

	## Gives the tile its look back once the engine's drag has ended (a drop, or a release over nothing). Polled per
	## frame because the drag's end is signalled to the control as a notification, which this helper cannot receive; the
	## tile may have been rebuilt by the drop, so every step re-checks it.
	func _watch_drop(c: Control, before: Color) -> void:
		var tree := Engine.get_main_loop() as SceneTree
		if tree == null:
			return
		await tree.process_frame
		while is_instance_valid(c) and c.is_inside_tree() and c.get_viewport() != null and c.get_viewport().gui_is_dragging():
			await tree.process_frame
		if is_instance_valid(c):
			c.modulate = before

	## Starts the coast after the finger lifts, from the speed over the last `FLING_WINDOW` of the stroke. Nothing
	## starts (no value is NOT a zero speed) when the stroke has fewer than two samples, spans under 5 ms, ended
	## more than `FLING_WINDOW` before the lift (the finger rested) or is slower than Android's minimum fling.
	func _begin_fling() -> void:
		var n := _samples.size()
		if n < 2:
			return
		var last: Vector2 = _samples[n - 1]
		if _now() - last.x > FLING_WINDOW:
			return
		var first := last
		for k in range(n - 2, -1, -1):
			var smp: Vector2 = _samples[k]
			if last.x - smp.x > FLING_WINDOW:
				break
			first = smp
		var span := last.x - first.x
		if span < 0.005:
			return
		var v := -(last.y - first.y) / span        ## content speed: the finger moving up scrolls further down.
		var dp := slop / 8.0
		if absf(v) < FLING_MIN_DP * dp:
			return
		_fling_v = clampf(v, -FLING_MAX_DP * dp, FLING_MAX_DP * dp)
		_fling_pending = 0.0
		_fling_last = _now()
		var tree := Engine.get_main_loop() as SceneTree
		if tree == null:
			return
		_flinging = true
		_note_positions()
		## A touch anywhere in the scroller above stops a coast on Android. A press on a child that lets events through
		## (most of them, after the arbitration) reaches the scroller's `gui_input`, so listen there too.
		if _anc != null and not _anc.gui_input.is_connected(_on_anc_input):
			_anc.gui_input.connect(_on_anc_input)
		if not tree.process_frame.is_connected(_fling_tick):
			tree.process_frame.connect(_fling_tick)

	## A press (touch or mouse) reaching the scroller above ends the coast.
	func _on_anc_input(ev: InputEvent) -> void:
		if (ev is InputEventScreenTouch and (ev as InputEventScreenTouch).pressed) 				or (ev is InputEventMouseButton and (ev as InputEventMouseButton).pressed):
			_stop_fling()

	## The target's own scroll offset in its own unit, or nothing: `[has_value, value]`. An `ItemList` and a `TextEdit` keep
	## it in their scroll bar, a popup in the `ScrollContainer` inside it; any other target scrolls only the scroller above.
	func _own_offset() -> Array:
		if target is ItemList:
			return [true, (target as ItemList).get_v_scroll_bar().value]
		if target is TextEdit:
			return [true, (target as TextEdit).scroll_vertical]
		if target is PopupMenu:
			var sc := _popup_scroller(target as PopupMenu)
			if sc != null:
				return [true, float(sc.scroll_vertical)]
		return [false, 0.0]

	## Remembers where the coast left both scrollers (see `_seen_anc`).
	func _note_positions() -> void:
		_seen_anc_set = _anc != null
		if _seen_anc_set:
			_seen_anc = _anc.scroll_vertical
		var own := _own_offset()
		_seen_own_set = bool(own[0])
		if _seen_own_set:
			_seen_own = float(own[1])

	## Whether either scroller is somewhere the coast did not leave it.
	func _moved_by_someone_else() -> bool:
		if _seen_anc_set and (_anc == null or not is_instance_valid(_anc) or _anc.scroll_vertical != _seen_anc):
			return true
		if _seen_own_set:
			var own := _own_offset()
			if not bool(own[0]) or absf(float(own[1]) - _seen_own) > 0.01:
				return true
		return false

	## One frame of the coast: speed falls linearly at `FLING_DECEL`, the distance is the mean speed times the
	## step (the step is capped at 50 ms so a stalled frame cannot throw the list). Stops at zero speed, when the
	## target is gone or hidden, or when the content cannot move though a whole pixel is owed (the end of the list).
	func _fling_tick() -> void:
		## Gone or hidden ends the coast. A `PopupMenu` is a `Window`, not a `CanvasItem`, so it has its own test.
		var shown := false
		if is_instance_valid(target):
			if target is CanvasItem:
				shown = (target as CanvasItem).is_visible_in_tree()
			elif target is Window:
				shown = (target as Window).visible
		if not _flinging or not shown or _moved_by_someone_else():
			_stop_fling()
			return
		var now := _now()
		var dt := clampf(now - _fling_last, 0.0, 0.05)
		_fling_last = now
		var speed := absf(_fling_v)
		var next := speed - FLING_DECEL * dt
		if next <= 0.0:
			_stop_fling()
			return
		_fling_pending += (speed + next) * 0.5 * dt * signf(_fling_v)
		_fling_v = signf(_fling_v) * next
		var took := _scroll_by(_fling_pending)
		_fling_pending -= took
		_note_positions()
		if absf(_fling_pending) >= 1.0 and absf(took) < 0.01:
			_stop_fling()

	## Ends a coast (a press, the end of the list, zero speed). Safe to call when none is running.
	func _stop_fling() -> void:
		_flinging = false
		_fling_v = 0.0
		_fling_pending = 0.0
		if _anc != null and is_instance_valid(_anc) and _anc.gui_input.is_connected(_on_anc_input):
			_anc.gui_input.disconnect(_on_anc_input)
		var tree := Engine.get_main_loop() as SceneTree
		if tree != null and tree.process_frame.is_connected(_fling_tick):
			tree.process_frame.disconnect(_fling_tick)

	## Scrolls `amount` px (positive = further down the content): the target first,
	## whatever it could not take goes to the ancestor scroller. Returns the px actually moved, so a coast
	## can carry what a whole-pixel scroller could not yet take.
	func _scroll_by(amount: float) -> float:
		var left := amount
		if target is ItemList:
			left = _bar((target as ItemList).get_v_scroll_bar(), left, 1.0)
		elif target is TextEdit:
			var te := target as TextEdit
			## Lines, accumulated here as a float and written through `scroll_vertical`: the
			## bar's own value is re-synced to a whole line by the box whenever it is written
			## in fractions, which fought every step of the drag (measured, 4.7.2).
			var lh := float(maxi(1, te.get_line_height()))
			var bar := te.get_v_scroll_bar()
			var top := maxf(0.0, bar.max_value - bar.page)
			var want := clampf(_te_f + left / lh, 0.0, top)
			left -= (want - _te_f) * lh
			_te_f = want
			te.scroll_vertical = want
			## Keep the (invisible) caret on a visible line without scrolling to it. Measured on
			## 4.7.2: with the caret left on line 0, the view snapped back to it as soon as the
			## gesture ended and the whole scroll was lost (bar written to 12.7, read back 0.0).
			## Not for an EDITABLE box: its caret is the user's, restored by `_edit_scroll_began`.
			if not te.editable:
				te.set_caret_line(te.get_first_visible_line(), false)
		elif target is PopupMenu:
			var sc := _popup_scroller(target as PopupMenu)
			if sc != null:
				var before := sc.scroll_vertical
				sc.scroll_vertical = before + int(round(left))
				left -= float(sc.scroll_vertical - before)
		if absf(left) >= 0.5 and _anc != null:
			var anc_before := _anc.scroll_vertical
			_anc_f += left
			_anc.scroll_vertical = int(round(_anc_f))
			_anc_f = float(_anc.scroll_vertical)
			left -= float(_anc.scroll_vertical - anc_before)
		return amount - left

	## The `ScrollContainer` inside a `PopupMenu`. 4.7.2 nests it three internal levels down
	## (PanelContainer > VBoxContainer > [search LineEdit, ScrollContainer], measured in
	## `_touchscroll_probe.gd`), so it is searched for, including internal children.
	func _popup_scroller(pm: PopupMenu) -> ScrollContainer:
		var st: Array = [pm]
		while not st.is_empty():
			var cur: Node = st.pop_back()
			for g in cur.get_children(true):
				if g is ScrollContainer:
					return g as ScrollContainer
				st.append(g)
		return null

	## Moves a scroll bar by `px / unit` (its own unit: px for an `ItemList`, lines
	## for a `TextEdit`) and returns the px it could not take.
	func _bar(bar: ScrollBar, px: float, unit: float) -> float:
		var before := bar.value
		bar.value = before + px / unit
		return px - (bar.value - before) * unit

## Passive STOP node -> PASS, so a drag that starts on it bubbles to the scroller.
##
## `RichTextLabel` is included only with `scroll_active` off: an active one scrolls
## itself by touch and must keep the event. Everything is gated on a vertical
## scroller above, on no `gui_input` listener and on no script (a node that
## handles input on purpose keeps STOP). Returns whether it changed anything.
static func touch_passive(c: Control) -> bool:
	if c == null or c.mouse_filter != Control.MOUSE_FILTER_STOP:
		return false
	## A `ProgressBar` is a display (12 of them sit STOP inside the tablet's docks and windows, measured 2026-11-23).
	if not (c is PanelContainer or c is Panel or c is ColorRect or c is TextureRect 			or c is NinePatchRect or c is Label or c is RichTextLabel or c is ProgressBar or c.get_class() == "Control"):
		return false
	## A `RichTextLabel` that sizes itself to its text (`fit_content`) never has a scroll of its
	## own to give; one that scrolls (`scroll_active` on, fixed height) keeps the event.
	if c is RichTextLabel and (c as RichTextLabel).scroll_active and not (c as RichTextLabel).fit_content:
		return false
	## A script is a reason to keep STOP only if it handles input (`faction_banner.gd` is a drawn
	## `Control` with a script and no handler, and was swallowing every drag over it).
	if c.get_script() != null and c.has_method("_gui_input"):
		return false
	## A listener counts only if some OTHER object connected it. The engine wires a few of its own
	## controls to themselves, and a `RichTextLabel` is listened to by its own `ScrollBar` (`drag_node`
	## forwarding, measured `ScrollBar::_drag_node_input` in `_touchscroll_probe.gd`); neither is a handler.
	for conn in c.get_signal_connection_list("gui_input"):
		var owner_obj := (conn["callable"] as Callable).get_object()
		if owner_obj != c and not (owner_obj is ScrollBar):
			return false
	if vertical_scroller_above(c) == null:
		return false
	c.mouse_filter = Control.MOUSE_FILTER_PASS
	return true

## Meta key a window sets on a control that HANDLES TAPS ITSELF (a drawn tile, a swatch: a `STOP` control with a
## `gui_input` listener, which `touch_passive()` rightly leaves alone) to ask the shell for the touch scroll. The
## shell's arbitration (`DccShell._touch_scroll_arbitrate`) then gives it the shared proxy through `touch_list()`, so a
## drag that starts on it scrolls the scroller above. The control must act on a tap through `is_tap()`, not on the
## press, or a scroll would also select it (the Asset library's `SlotCell`, 2026-11-12).
const TAP_META := "touch_tap_control"

## Meta key holding a `Callable` that returns `{"data": Variant, "preview": Control}` -- or `{}` for "nothing to carry"
## -- on a control that may be picked up by a LONG PRESS on touch (owner, 2026-11-12). The shared `TouchScroll` proxy
## (attached through `TAP_META`/`touch_list`) waits `TouchScroll.LIFT_HOLD_SEC`; a finger that stays within the slop
## for that long lifts the control through `Control.force_drag()`, so the drop targets' `_can_drop_data`/`_drop_data`
## run exactly as for a mouse drag; a finger that moves first scrolls instead. The control's own `_get_drag_data` must
## answer `null` on touch (the engine's drag threshold, 10 px, is below the 8 dp slop on a dense phone).
const LIFT_META := "touch_lift_payload"

## Whether `ev` is the event a tap on `c` acts on. On a pointer build that is the left press, as it has always been. On
## a touch composition it is the left RELEASE of a gesture that did not become a scroll: acting on the press would
## select the tile (and in the Asset library move to the inspector pane) at the moment a scroll begins, and rebuild the
## nodes under the finger. `c` is the control the listener is on; one without the shared proxy attached (it has no
## scroller above, or the shell has not walked it yet) counts as "did not scroll".
static func is_tap(ev: InputEvent, c: Control) -> bool:
	var mb := ev as InputEventMouseButton
	if mb == null or mb.button_index != MOUSE_BUTTON_LEFT:
		return false
	if not DccTheme.is_touch():
		return mb.pressed
	if mb.pressed:
		return false
	if c != null and c.has_meta("_touch_scroll"):
		var ts = c.get_meta("_touch_scroll")
		if ts is TouchScroll and ((ts as TouchScroll).scrolling):
			return false
	return true

## Gives an `ItemList`, a `TextEdit` or a control carrying `TAP_META` the touch scroll the engine lacks. A list
## with no scroller above it still scrolls itself, so this is not gated on one.
static func touch_list(c: Control, slop_px: float) -> bool:
	if c == null or c.has_meta("_touch_scroll"):
		return false
	if c is TextEdit:
		## A READ-ONLY text area (credits, generation info, diagnostics) has nothing to select that a
		## finger needs, and measured on 4.7.2 its emulated mouse drag runs `adjust_viewport_to_caret`
		## after every step and undoes each scroll this proxy makes (bar written, value read back 0.0).
		## Selecting is therefore switched off for it; the cost, stated: no touch selection or copy in a
		## read-only text box on the phone.
		##
		## An EDITABLE one (2026-11-12) keeps its focus, caret and selection handling, and the proxy
		## undoes what a press did once the gesture turns into a scroll (`TouchScroll._edit_before` and
		## `_edit_scroll_began`). `editable` is read at each press, not here, so a box that is switched
		## between the two later is treated as what it is at the moment.
		var te := c as TextEdit
		if not te.editable:
			te.selecting_enabled = false
			te.focus_mode = Control.FOCUS_NONE
			te.drag_and_drop_selection_enabled = false
			te.context_menu_enabled = false
	var ts := TouchScroll.new()
	ts.target = c
	ts.slop = maxf(1.0, slop_px)
	c.set_meta("_touch_scroll", ts)       ## Keeps the RefCounted alive with the node.
	c.gui_input.connect(ts.on_control_input)
	if c is TextEdit:
		c.focus_entered.connect(ts._note_focus)
	return true

## Keeps the shell's touch input as it was before Godot 4.8 (2026-12-15). From 4.8 on, Android sends a SECOND
## `InputEventScreenTouch` with `pressed` AND `long_press` set while a finger rests (godotengine PR 122865; its handler
## cannot be switched off). Every hold in this shell runs its own timer from the one real press, so a second press
## restarted the tool fan and the phone rows' hold, and would close a card that the hold had just opened.
##
## Connect it once, on the ROOT window, before anything else listens there: `window_input` is emitted before the event
## is routed, with the same object, so turning it here into the cancelled release of a finger that does not exist
## reaches no control. It must never touch an ordinary press, release or drag. A no-op on 4.7, which has no
## `long_press` property (`get()` answers null). Checked by `_longpress48_probe.gd`.
static func drop_long_press_touch(root: Window) -> void:
	root.window_input.connect(func(ev: InputEvent) -> void:
		var t := ev as InputEventScreenTouch
		if t == null or t.get("long_press") != true:
			return
		t.pressed = false
		t.canceled = true
		t.index = 99                         ## Android's pointer ids stop at 31, so no finger owns this one.
		t.position = Vector2(-1e6, -1e6))    ## On no control and off the map.

## Gives a `PopupMenu` (an `OptionButton`'s or `MenuButton`'s list) release-select
## and a touch drag scroll. See `TouchScroll.on_popup_input`.
static func touch_popup(pm: PopupMenu, slop_px: float) -> bool:
	if pm == null or pm.has_meta("_touch_scroll"):
		return false
	var ts := TouchScroll.new()
	ts.target = pm
	ts.slop = maxf(1.0, slop_px)
	pm.set_meta("_touch_scroll", ts)
	pm.window_input.connect(ts.on_popup_input)
	return true

## **Repaint-on-palette-flip**, for the two inputs whose appearance is carried
## by something `DccShell`'s recolour walks cannot reach: an `ImageTexture`
## (nothing can reach inside one -- `_style_popup_marks()` above carries the
## same exposure and says so) and the `*_icon_modulate` colour family, which is
## not in `_THEME_COLOR_OVERRIDES`. Both lists live in `dcc_shell.gd`, which
## this pass does not own.
##
## `Theme.emit_changed()` is the last thing `DccShell._recolor_project_theme()`
## does, so every `Control` in the tree gets `theme_changed` on a flip, and
## this is the cheapest hook that already exists.
##
## **The guard is the palette itself rather than a re-entrancy flag**, and the
## order below is the whole reason it terminates: `painter` sets theme
## overrides and *each one re-emits `theme_changed`*, so the handler is
## guaranteed to be called from inside itself. Writing the meta before the
## paint means the re-entrant call finds it already equal to the live palette
## and returns. The first paint runs before the connection exists, so it cannot
## recurse at all.
const PALETTE_META := "dcc_palette_dark"

## Paints `ctl` now via `painter` and again whenever the palette flips (the
## `theme_changed` signal fires for every theme edit, so the stored
## [`PALETTE_META`] guards against re-entry; see the comment above).
static func _palette_watch(ctl: Control, painter: Callable) -> void:
	ctl.set_meta(PALETTE_META, DccTheme.is_dark())
	ctl.set_meta(PAINTER_META, painter)
	painter.call()
	ctl.theme_changed.connect(func() -> void:
		## Held: `DccShell.rebuild_theme()` is reading and rewriting colours, and a painter that runs now writes the NEW
		## palette's ink where that walk then reads it as the old palette's (see `palette_hold()`).
		if _palette_hold > 0:
			return
		if bool(ctl.get_meta(PALETTE_META, DccTheme.is_dark())) == DccTheme.is_dark():
			return
		ctl.set_meta(PALETTE_META, DccTheme.is_dark())
		painter.call())

## The painter a [`_palette_watch`] control repaints itself with, kept on the control so [`palette_release`] can run it
## without the signal.
const PAINTER_META := "dcc_palette_painter"

## Depth of the holds taken by [`palette_hold`]; `_palette_watch`'s handlers do nothing while it is above 0.
static var _palette_hold := 0

## **Stops the painters of [`_palette_watch`] answering `theme_changed`, until [`palette_release`].** Owner, 2026-12-24: the
## seed and width of New world, and every number field, drew `#eeece7` on a pale field in the light colours. The palette
## flip (`DccShell.rebuild_theme()`) reads every colour a control carries as the OLD palette's token and writes the
## new palette's, and it edits the theme and every override on the way, each edit a `theme_changed` that made the painter
## run at once: the painter wrote the light ink `#111210` (`text_bright`), and the walk, reaching the same control a
## moment later, took it for the dark palette's `panel_alt` (`#111210` too) and wrote the light `panel_alt`. Held, the
## walk sees only what was painted before the flip, and the painters run once, after it, from tokens. Counted, so that
## a hold inside a hold ends with the outer one.
static func palette_hold() -> void:
	_palette_hold += 1

## Ends one [`palette_hold`], and at the last one repaints every watched control under `root` that still shows the other
## palette: the work the held `theme_changed` signals would have done, in the order that cannot be read back as old.
static func palette_release(root: Node) -> void:
	_palette_hold = maxi(0, _palette_hold - 1)
	if _palette_hold == 0:
		_palette_repaint(root)

static func _palette_repaint(n: Node) -> void:
	if n is Control and n.has_meta(PAINTER_META) \
			and bool(n.get_meta(PALETTE_META, DccTheme.is_dark())) != DccTheme.is_dark():
		## Before the paint, as `_palette_watch` does: each override the painter sets re-emits `theme_changed`.
		n.set_meta(PALETTE_META, DccTheme.is_dark())
		(n.get_meta(PAINTER_META) as Callable).call()
	for c in n.get_children(true):
		_palette_repaint(c)

## Draws the four switch icons (checked/unchecked, enabled/disabled) onto `cb`
## at the touch or pointer size and neutralises Godot's icon tint. Called via
## [`_palette_watch`]; must be idempotent.
static func _paint_switch(cb: BaseButton) -> void:
	var touch := DccTheme.is_touch()
	## Owner, 2026-11-13, on the OnePlus 6T: *"selection switches are ridiculously small"*. The 40 x 22 (touch) and
	## 30 x 17 (pointer) figures are canvas units, and the phone's main viewport has no content scale, so on a
	## sheet the glyph was 40 x 22 PHYSICAL px: 14 x 8 dp at 2.8125, a 44 dp tap box around a dot. The unit is
	## stored on the control by `phone_switch()` (called from `DccShell.phone_fit()` with the phone unit) and read
	## here, so a palette flip's repaint (`_palette_watch()`) keeps the size. 1.0 everywhere else: a phone WINDOW's
	## content scale already scales the texture, and desktop and tablet are unchanged.
	## `SWITCH_UNIT_META` holds the unit already multiplied by `PHONE_SWITCH_BOOST` (1.0 = never phone-fitted), so a
	## window switch (local unit 1.0, boosted 1.3) and a sheet switch share this one line.
	var unit := float(cb.get_meta(SWITCH_UNIT_META, 1.0))
	var w := int(round((40 if touch else 30) * unit))
	var h := int(round((22 if touch else 17) * unit))
	var knob := int(round((18 if touch else 13) * unit))
	cb.add_theme_icon_override("checked", _switch(w, h, knob, true))
	cb.add_theme_icon_override("unchecked", _switch(w, h, knob, false))
	cb.add_theme_icon_override("checked_disabled", _switch(w, h, knob, true, false))
	cb.add_theme_icon_override("unchecked_disabled", _switch(w, h, knob, false, false))
	## **Identity modulate, and it has to be per-instance.** Godot 4.7's
	## `CheckBox` tints its icon with `checkbox_checked_color` /
	## `checkbox_unchecked_color`, which `res://theme/dark_theme.tres` sets and
	## which therefore reached these four textures *after* they were drawn --
	## so `e830112`'s stylebox proof measured zero movement while the switch on
	## the screen was the wrong colour. Measured by `_ckpix_probe`: the ON knob
	## arrived `#cc9644` instead of the canvas `--ink` `#e8ebec`, and the
	## disabled knob `#53401e` instead of `#5f6468`.
	##
	## **Two names cover four slots.** The same probe's `[5]` block forces only
	## this pair on a *disabled* switch and gets `#5f6468` back exactly, so
	## `checked_disabled` and `unchecked_disabled` modulate from these two as
	## well and there is nothing to add for them.
	##
	## **Not a theme item, and that is not a style preference.** Two reasons,
	## both measured. (1) The bare `CheckBox.new()` sites (the journey planner's
	## among them) draw Godot's own check glyph and *need* the tint
	## kept; one theme item cannot be both an identity and a tint. (2)
	## `_cklight_probe`'s `[4]` block runs the shipping
	## `DccShell._recolor_project_theme()` path over pure white and watches it
	## come back rewritten, because white has no exact-RGBA token and falls
	## into the RGB-only pass against `line` = `Color(1,1,1,.10)`. A white
	## entry in the resource would not survive one palette flip. Here it is a
	## literal on the instance, so `_palette_watch()` re-asserts it unchanged.
	cb.add_theme_color_override("checkbox_checked_color", Color(1, 1, 1))
	cb.add_theme_color_override("checkbox_unchecked_color", Color(1, 1, 1))


## Meta key: per icon slot of a bare switch, `[source, made]`: the icon `phone_switch()` scaled and the one it made of it.
const SWITCH_SOURCE_META := "dcc_switch_source"

## Meta key: the phone unit a switch was last painted at (see `phone_switch()` and `_paint_switch()`).
const SWITCH_UNIT_META := "dcc_switch_unit"
## The shortest a bare (unpainted) `CheckBox` / `CheckButton` glyph may be on the phone, in phone units. A labelled
## judgement: the painted switch is 22 units tall (`Cartalith Android.dc.html`, `AND:311`); Godot's stock check
## mark is about 16 px, which at the phone unit is still a 6 dp dot beside a 44 dp tap box. 29 matches the boosted switch (22 x 1.3).
const PHONE_BARE_GLYPH_UNITS := 29
## A phone switch is drawn this much larger than the canvas figure (40 x 22 units). A labelled judgement, not a
## measurement: the owner called the switches "ridiculously small" (2026-11-13), and Material 3's switch is 52 x 32 dp,
## so 1.3 (52 x 29 units) lands near it while the 44 dp tap box still holds the glyph with room to spare.
const PHONE_SWITCH_BOOST := 1.3

## Makes a phone surface's `CheckBox` or `CheckButton` glyph as large as the rest of the phone's controls, from
## `DccShell.phone_fit()` (so every phone surface that is fitted gets it through the one walk, not per control).
## `unit` is the same figure `phone_fit()` scales fonts and minimum sizes by: the phone unit on the main viewport,
## 1.0 inside a phone window whose content scale does the scaling (nothing to do then, and nothing is done).
##
## A switch `toggle()` painted (it carries `PALETTE_META`) is repainted at `unit` by `_paint_switch()`, which also
## keeps that size on a palette flip. A bare control (a `CheckBox.new()` nothing painted, or a `CheckButton`) keeps Godot's own glyph, because its tint is wanted there, but each of the four
## state icons is rescaled so it is at least `PHONE_BARE_GLYPH_UNITS` units tall (and never smaller than the stock
## icon times `unit`). Idempotent: the unit is stored and a second call at the same unit does nothing.
static func phone_switch(cb: BaseButton, unit: float, in_window: bool = false) -> void:
	if not (cb is CheckBox or cb is CheckButton) or (unit <= 1.0 and not in_window):
		return
	## Owner leftover, 2026-11-13: a switch inside a phone WINDOW (Preferences, the planner, ...) is laid out in the
	## window's own units (`unit` 1.0; its content scale does the scaling), so it kept the un-boosted 40 x 22 glyph
	## the sheets had before `PHONE_SWITCH_BOOST`. `in_window` (the caller found a content-scaled ancestor
	## `Window`) boosts it in those local units; the compositor then scales it by the window's own factor.
	var local := maxf(unit, 1.0)
	var mult := local * PHONE_SWITCH_BOOST
	if cb.has_meta(SWITCH_UNIT_META) and is_equal_approx(float(cb.get_meta(SWITCH_UNIT_META)), mult):
		return
	cb.set_meta(SWITCH_UNIT_META, mult)
	if cb.has_meta(PAINTER_META):
		(cb.get_meta(PAINTER_META) as Callable).call()   ## `_paint_switch` or `_paint_tick`; both read the unit
		return
	unit = local
	## Always scaled from the source, never from an icon made here: a new unit (a phone turned, a window entered) scaled
	## the last result again, 76, 148, 388 px on the real shell in one round of `_ms1swap_probe --leg glyphs`, and out of
	## memory when left to run (2026-12-27). An icon something else has set since is a new source.
	var held: Dictionary = cb.get_meta(SWITCH_SOURCE_META, {})
	for slot in ["checked", "unchecked", "checked_disabled", "unchecked_disabled",
			"radio_checked", "radio_unchecked"]:
		if not cb.has_theme_icon(slot):
			continue
		var tex: Texture2D = cb.get_theme_icon(slot)
		var was: Array = held.get(slot, [])
		if not was.is_empty() and was[1] == tex:
			tex = was[0]
		if tex == null or tex.get_height() <= 0:
			continue
		var scale: float = maxf(unit, float(PHONE_BARE_GLYPH_UNITS) * unit / float(tex.get_height()))
		var img: Image = tex.get_image()
		if img == null or img.is_empty():
			continue
		img = img.duplicate()
		img.resize(maxi(1, int(round(img.get_width() * scale))), maxi(1, int(round(img.get_height() * scale))),
			Image.INTERPOLATE_LANCZOS)
		var made := ImageTexture.create_from_image(img)
		held[slot] = [tex, made]
		cb.add_theme_icon_override(slot, made)
	cb.set_meta(SWITCH_SOURCE_META, held)

## Colours a `SpinBox`'s four arrow states from palette tokens. The eight
## `*_icon_modulate` names are not in `DccShell._THEME_COLOR_OVERRIDES`, which is
## why [`_palette_watch`] has to re-run this on a palette flip.
static func _paint_spin_arrows(sb: SpinBox) -> void:
	for side in ["up", "down"]:
		sb.add_theme_color_override(side + "_icon_modulate",
			DccTheme.c("text_secondary"))
		sb.add_theme_color_override(side + "_hover_icon_modulate",
			DccTheme.c("accent"))
		sb.add_theme_color_override(side + "_pressed_icon_modulate",
			DccTheme.c("accent"))
		sb.add_theme_color_override(side + "_disabled_icon_modulate",
			DccTheme.c("text_ghost"))
		## **The arrows are drawn in the colour of the icon, not of the modulate.** Measured 2026-12-24 on 4.8 (`_nwlook_probe.gd`
		## legs arrows2 and ink): overriding the eight `*_icon_modulate` names above to red or to black changes no pixel of the
		## strip, and the stock arrows are white, so in the light colours they vanished on the pale field (owner: "the arrows of
		## the seed, the width ... near-white on a pale field"). The modulate names are kept (a build that honours them needs
		## no second source), and each state's icon is redrawn in the same ink, the stock shape and alpha kept.
		for pair in [["", "text_secondary"], ["_hover", "accent"], ["_pressed", "accent"], ["_disabled", "text_ghost"]]:
			var name: String = side + String(pair[0])
			var stock := sb.get_theme_icon(name)
			var img: Image = stock.get_image() if stock != null else null
			if img == null or img.is_empty():
				continue
			img = img.duplicate()
			var ink := DccTheme.c(String(pair[1]))
			for y in img.get_height():
				for x in img.get_width():
					var a := img.get_pixel(x, y).a
					img.set_pixel(x, y, Color(ink.r, ink.g, ink.b, a * ink.a))
			var tex := ImageTexture.create_from_image(img)
			tex.set_size_override(stock.get_size())
			sb.add_theme_icon_override(name, tex)

## **The canvas's toggle is a switch, not a check box.** Read off the PC
## artboard, which draws it in three places (`ENV:76`, `ENV:365`, `ENV:846`)
## with one state table (`ENV:1354`, `ENV:1838`):
##
##   track  width:30px;height:17px;border-radius:999px;background:{{ togBg }}
##   knob   width:13px;height:13px;border-radius:50%;top:2px;left:{{ togX }}px
##   togBg  v ? var(--acc) : var(--sur)        togX  v ? 15 : 2
##   knob   background:var(--ink)
##
## `CheckBox` draws its state from four theme *icons*, so the switch arrives as
## a texture the same way `_style_popup_marks()`'s marks do. Nothing about the
## node changes: still a `BaseButton`, still the tap target `toggle()`'s header
## sizes, still `button_pressed`. Only what it paints.
##
## **The touch pair is borrowed, and labelled as borrowed.**
## `Cartalith Tablet.dc.html` contains no switch at all (`grep togBg` returns
## nothing in it), so there is no tablet literal to read;
## `Cartalith Android.dc.html` draws `width:40px;height:22px` with an `18px`
## knob at `top:2px` (`AND:311`, `AND:440`, `AND:521`). **Geometry only.** That
## canvas's own colours -- `--chip` off, `--accInk`/`--sec` knob -- are not
## borrowed with it, because the PC canvas is the one `DccTheme`'s palette is
## derived from and mixing the two gives a toggle that matches neither.
##
## `left:2px` / `left:15px` on a 30 px track with a 13 px knob is 2 px of inset
## at both ends, which is what generalises to the 40/18 pair rather than the
## two literals themselves.
static func _switch(w: int, h: int, knob: int, on: bool,
		enabled: bool = true) -> ImageTexture:
	var track := DccTheme.c("accent") if on else DccTheme.c("bg")
	var pin := DccTheme.c("text_bright")
	if not enabled:
		track = DccTheme.c("sunken")
		pin = DccTheme.c("text_ghost")
	## Drawn at the canvas unit and presented at w x h (`_raster_px`); every figure below is in raster texels.
	var size := Vector2i(w, h)
	var k := float(_raster_px(h)) / float(h)
	w = _raster_px(w)
	h = _raster_px(h)
	knob = roundi(knob * k)
	var img := Image.create(w, h, false, Image.FORMAT_RGBA8)
	img.fill(Color(0, 0, 0, 0))
	var r := h * 0.5
	var half := Vector2(w, h) * 0.5
	var inset: float = (h - knob) * 0.5   ## 2 px at the canvas figures (22-18, 17-13), and it scales with `phone_switch()`.
	var kx: float = (w - inset - knob * 0.5) if on else (inset + knob * 0.5)
	var kc := Vector2(kx, h * 0.5)
	for y in h:
		for x in w:
			var p := Vector2(x + 0.5, y + 0.5)
			## Signed distance to a rounded rectangle, so the pill's ends are
			## antialiased by the same one-pixel coverage ramp `_round_dot()`
			## uses. `half - r` collapses to the spine when `r == h / 2`.
			var q := Vector2(absf(p.x - half.x) - (half.x - r),
				absf(p.y - half.y) - (half.y - r))
			var d: float = Vector2(maxf(q.x, 0.0), maxf(q.y, 0.0)).length() \
				+ minf(maxf(q.x, q.y), 0.0) - r
			var cover: float = clampf(0.5 - d, 0.0, 1.0)
			if cover <= 0.0:
				continue
			var kcov: float = clampf(knob * 0.5 - (p - kc).length() + 0.5, 0.0, 1.0)
			var rgb := track.lerp(pin, kcov)
			img.set_pixel(x, y, Color(rgb.r, rgb.g, rgb.b, cover))
	return _presented(img, size)

## A tick box with its name beside it, for a list of choices (`toggle()` is the switch at the end of a row). The box is drawn
## here because Godot's own unticked one is dark on dark: on the dark card nothing was to be seen but the name (2026-12-24).
## Its frame has the ink of quiet text, 4.5 : 1 or more on the card in both palettes.
static func tick_box(parent: Control, text: String, on: bool) -> CheckBox:
	var cb := CheckBox.new()
	cb.text = text
	cb.button_pressed = on
	cb.focus_mode = Control.FOCUS_NONE
	if DccTheme.is_touch():
		cb.custom_minimum_size.y = DccTheme.PHONE_TAP_MIN
	for state in ["normal", "hover", "pressed", "hover_pressed", "disabled", "focus"]:
		cb.add_theme_stylebox_override(state, DccTheme.empty())
	_palette_watch(cb, func() -> void: _paint_tick(cb))
	parent.add_child(cb)
	return cb

## Draws the two states of a [`tick_box`]; idempotent, called again by `_palette_watch` and by `phone_switch()`, whose unit it
## reads. 17 px, 22 on touch: the heights of the switch.
static func _paint_tick(cb: CheckBox) -> void:
	var px := roundi((22 if DccTheme.is_touch() else 17) * float(cb.get_meta(SWITCH_UNIT_META, 1.0)))
	for on in [true, false]:
		cb.add_theme_icon_override("checked" if on else "unchecked", _tick(px, on))
		## A box that cannot be changed still says what it holds: the same box in quiet ink (Godot's own is 2 to 1).
		cb.add_theme_icon_override("checked_disabled" if on else "unchecked_disabled", _tick(px, on, false))
	cb.add_theme_color_override("checkbox_checked_color", Color(1, 1, 1))   # no tint: see `_paint_switch`
	cb.add_theme_color_override("checkbox_unchecked_color", Color(1, 1, 1))

## One tick box as a texture: an accent square with a mark, or a frame round the field ground. `live` false (a
## disabled box) has quiet ink where the accent is.
static func _tick(px: int, on: bool, live: bool = true) -> ImageTexture:
	var n := _raster_px(px)
	var img := Image.create(n, n, false, Image.FORMAT_RGBA8)
	var fill := DccTheme.c("accent") if live else DccTheme.quiet_ink("panel")
	var frame := fill if on else DccTheme.quiet_ink("panel")
	var ground := fill if on else DccTheme.c("sunken")
	var edge := maxi(1, roundi(n * 0.09))
	for y in n:
		for x in n:
			img.set_pixel(x, y, frame if mini(mini(x, y), mini(n - 1 - x, n - 1 - y)) < edge else ground)
	if on:
		var ink := DccTheme.c("accent_ink")
		var a := Vector2(0.22, 0.52) * n
		var b := Vector2(0.42, 0.72) * n
		var c := Vector2(0.78, 0.30) * n
		for y in n:
			for x in n:
				var p := Vector2(x + 0.5, y + 0.5)
				var d := minf(p.distance_to(Geometry2D.get_closest_point_to_segment(p, a, b)), p.distance_to(Geometry2D.get_closest_point_to_segment(p, b, c)))
				img.set_pixel(x, y, img.get_pixel(x, y).lerp(ink, clampf(n * 0.075 - d + 0.5, 0.0, 1.0)))
	return _presented(img, Vector2i(px, px))

## A filled circle as an `ImageTexture`, drawn rather than loaded because this
## shell ships no bitmaps and a theme switch has to be able to redraw it.
## Antialiased by a one-pixel coverage ramp at the rim; anything cheaper reads
## as a polygon at 22 dp on a 510 ppi panel.
static func _round_dot(px: int, color: Color) -> ImageTexture:
	var n := _raster_px(px)
	var img := Image.create(n, n, false, Image.FORMAT_RGBA8)
	img.fill(Color(color.r, color.g, color.b, 0.0))
	var c := (n - 1) * 0.5
	for y in n:
		for x in n:
			var d := Vector2(x - c, y - c).length()
			var a: float = clampf(c - d + 0.5, 0.0, 1.0)
			if a > 0.0:
				img.set_pixel(x, y, Color(color.r, color.g, color.b, a * color.a))
	return _presented(img, Vector2i(px, px))

## The texels a drawn mark of `px` layout pixels is rasterised at: `px` times the tablet's canvas unit
## (`DccIcons.canvas_unit`, 2.225 on the Pad 3; 1 on the desktop and the phone). A mark rasterised at `px` was
## magnified by the root's content scale and drew soft (owner, 2026-12-05: "symbols quickly unsharp").
static func _raster_px(px: int) -> int:
	return maxi(1, roundi(float(px) * maxf(1.0, DccIcons.canvas_unit)))

## `img` as a texture that reports `size` (what every consumer lays out against) whatever its raster, the same
## presentation `DccIcons.get_icon` uses (`ImageTexture.set_size_override`). Never changes a layout size.
static func _presented(img: Image, size: Vector2i) -> ImageTexture:
	var tex := ImageTexture.create_from_image(img)
	if img.get_size() != size:
		tex.set_size_override(size)
	return tex

## A text field -- the canvas's Tile size / World bounds / Destination wells
## and the Asset library's search.
##
## **Filled, borderless, rounded** -- corrected 2026-09-07 with the rest of the
## inputs. What stood here was `box(border, "", px, py)`: a hairline rectangle
## over nothing, square-cornered because `DccTheme.outline()` never sets a
## corner radius. The canvas draws the opposite of all three, in four places:
##
##   ENV:222 / ENV:498 / ENV:1101 / ENV:1118
##   background:var(--ins);border:none;border-radius:8px;
##   min-height:var(--ctl);padding:2..4px 11px;color:var(--ink);outline:none
##
## **This one can be fixed in place where `DccTheme.outline()` could not**, and
## the difference is the whole test the button pass used: `grep -rn
## "DccWidgets.well("` returns 12 call sites and all 12 are `LineEdit`s. There
## is no non-field caller to repaint by accident, so the blast radius is the
## control this change is about.
##
## `px`/`py` are untouched on purpose -- every caller either takes the 9/4
## default or passes its own, and moving them moves layout at all 12 sites.
## The canvas's `11px` is a horizontal figure this pass does not spend its
## invariance budget on.
##
## Ink moves `text` -> `text_bright`, which is the canvas's `color:var(--ink)`
## on every one of those four inputs; `text` is `--body`, one step down.
static func well(le: Control, px: int = 9, py: int = 4, accent: bool = false) -> void:
	var norm := DccTheme.field_box("normal", px, py)
	if accent:
		norm.border_color = DccTheme.c("accent")
		norm.set_border_width_all(1)
	le.add_theme_stylebox_override("normal", norm)
	le.add_theme_stylebox_override("focus", DccTheme.field_box("focus", px, py))
	le.add_theme_stylebox_override("read_only",
		DccTheme.field_box("read_only", px, py))
	le.add_theme_font_override("font", DccTheme.mono(0))
	le.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
	le.add_theme_color_override("font_color", DccTheme.c("text_bright"))
	le.add_theme_color_override("caret_color", DccTheme.c("accent"))
	## **Selected text, and the eighth colour item.** `selection_color` comes
	## from `dark_theme.tres` as `accent` at `a=0.35` and does follow the
	## palette; `font_selected_color` does **not** -- it is `#ffffff` out of
	## Godot's own default theme, which nothing in this shell remaps. On the
	## light palette that puts white glyphs on the pale tan band the accent
	## composites to: `_cklight_probe` measured the band at `#d3bb99` and the
	## brightest glyph at `#f6f1ea`, **1.26:1**, i.e. selecting text made it
	## disappear. Holding the field's own ink through the selection is the
	## same move the canvas makes for `::selection` nowhere at all -- it draws
	## no selection state -- so this is derived, and derived the cheap way:
	## the ink that already reads on this ground keeps reading on a wash of it.
	_palette_watch(le, func() -> void:
		le.add_theme_color_override("font_selected_color",
			DccTheme.c("text_bright"))
		## The placeholder and the read-only value at 4.5 : 1 (`DccTheme.quiet_ink()`): a derived ink, so painted here and not
		## remapped.
		le.add_theme_color_override("font_placeholder_color", DccTheme.quiet_ink())
		le.add_theme_color_override("font_uneditable_color", DccTheme.quiet_ink()))

## Borderless, ghost -- the only place in a window a button carries no outline.
static func text_button(parent: Control, text: String, on_press: Callable) -> Button:
	var b := Button.new()
	b.text = text
	b.flat = true
	b.focus_mode = Control.FOCUS_NONE
	b.add_theme_font_override("font", DccTheme.mono(0))
	b.add_theme_font_size_override("font_size", DccTheme.FS_MICRO)
	b.add_theme_color_override("font_color", DccTheme.c("text_dim"))
	b.add_theme_color_override("font_hover_color", DccTheme.c("accent"))
	b.add_theme_color_override("font_disabled_color", DccTheme.c("text_ghost"))
	b.add_theme_stylebox_override("normal", DccTheme.empty())
	b.add_theme_stylebox_override("hover", DccTheme.empty())
	b.add_theme_stylebox_override("pressed", DccTheme.empty())
	b.add_theme_stylebox_override("disabled", DccTheme.empty())
	b.pressed.connect(on_press)
	## **The phone tap floor, applied where the target is MADE.**
	##
	## `text_button` is borderless and sized by its own text, so at `FS_MICRO`
	## it lands around 28 x 13 px -- measured by `_phonechrome_probe.gd` on
	## `SectionStrip`'s "close", which is the Measure tool's only way out of
	## the profile strip and the smallest tappable thing in the phone shell.
	##
	## `DccShell._ptap()` cannot reach it: that is an instance method on the
	## shell and this is a static factory. `DccTheme.is_phone()` and
	## `phone_scale()` are published as statics for exactly this case -- see
	## their own comments.
	##
	## `DCC_SHELL_SPEC.md` §13: "Minimum target 44 px, measured inside the safe
	## area, with no exceptions." Scaled, because 44 is a reference-unit figure
	## and the phone composition is drawn at `_pscale`'s factor; an unscaled 44
	## is 16 dp on the 6T, which is the same mistake `_ptap()` carried until
	## this session.
	if DccTheme.is_phone():
		var tap := int(round(DccTheme.PHONE_TAP_MIN * DccTheme.phone_scale()))
		b.custom_minimum_size = Vector2(tap, tap)
	parent.add_child(b)
	return b

## A column header band: ground, a bottom hairline, and a horizontally padded
## row centred in it. Returns the row to fill. 28 px on both canvas screens.
static func band(parent: Control, pad_x: int, gap: int = 14, height: int = 28) -> HBoxContainer:
	var wrap := PanelContainer.new()
	wrap.add_theme_stylebox_override("panel", DccTheme.panel("bg", {"bottom": 1}))
	wrap.custom_minimum_size.y = height
	var pad := MarginContainer.new()
	pad.add_theme_constant_override("margin_left", pad_x)
	pad.add_theme_constant_override("margin_right", pad_x)
	wrap.add_child(pad)
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", gap)
	row.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	pad.add_child(row)
	parent.add_child(wrap)
	return row

# ---------------------------------------------------------------------------
# Phone treatment for a free-floating window
#
# Three windows landed this session as plain `AcceptDialog`s authored at
# desktop sizes -- 400x640, 880x620, 940x660 -- on a shell whose phone screen
# is 393 dp wide. Both halves of this shell's twice-recorded window bug class
# were present in all three, so both are fixed in one place rather than three:
#
#   1. `wrap_controls`, which `AcceptDialog` turns ON in its constructor. The
#      window then grows to fit its content instead of letting the content
#      scroll, and walks off the bottom of the screen -- taking the buttons
#      with it (`GUI_GAP_REGISTER.md`, and the same fix in
#      `asset_library_window.gd` and `data_manager_window.gd`). Wrong on every
#      platform, so it is applied unconditionally.
#   2. Desktop pixels on a phone. `open_project_dialog.gd` established the
#      answer and its reasoning holds unchanged here: fill the screen and let
#      `content_scale_factor` map the desktop-authored composition onto the
#      canvas's own 393 dp reference, so one layout serves both form factors
#      instead of a second set of constants per window.
#
# What that precedent does NOT solve is touch target size -- a content scale
# maps 24 authored px onto 24 *dp*, which is still half of §13's floor. That
# is `DccShell.phone_fit(dlg, 1.0)`'s job, called by each window after its
# body is built; `1.0` because the compositor has already applied the scale
# once and applying it again here would square it.
# ---------------------------------------------------------------------------

## Once, from `setup()`. Returns whether this is a phone, so the caller can
## build a stacked layout instead of a side-by-side one -- the one thing a
## content scale cannot fix, since a 264 px companion column beside a 393 dp
## body leaves the body 129 px no matter what it is scaled by.
##
## **Ruling AZ** (`LARGE_ITEM_RULINGS.md`, 2026-09-28), "Exit buttons are
## inconsistent across windows": Close for a window that only shows things or
## applies changes live; OK / Cancel only where changes are held until a
## confirm. `ok_button_text = "Close"` used to run on the phone branch only,
## which is why `faction_roster_window.gd`, `place_editor_window.gd` and
## `settlement_types_window.gd` -- all three apply every edit live, with no
## `confirmed` handler of their own -- fell through to `AcceptDialog`'s stock
## "OK" on desktop and tablet while reading "Close" on a phone. Hoisting the
## assignment above the branch is the one-helper fix: every plain window that
## calls `phone_window()` now gets Close everywhere, and every held-change
## dialog that calls it (`new_world_dialog.gd`'s "Create", the vault's
## "Write to Markdown", `menus.gd`'s "Save"/"Replace"/"Forget", ...) already
## sets its own `ok_button_text` (or `get_ok_button().text`) AFTER this call,
## so the default is simply overwritten there, exactly as it already was on
## the phone branch.
static func phone_window(dlg: AcceptDialog, host) -> bool:
	dlg.wrap_controls = false
	dlg.ok_button_text = "Close"
	if host == null or not host.has_method("is_phone") or not host.is_phone():
		_desktop_window_size(dlg)
		## PW-1: the single decision point for "is this window a native OS window".
		## With the pop-out setting off (the default) this sets `force_native = false`
		## and nothing else, so no native window can exist (`popout_host.gd`).
		PopoutHost.prepare(dlg)
		return false
	## The embedded window's own title bar is drawn by the PARENT viewport, at
	## the parent's scale -- so it does not grow with `content_scale_factor` and
	## its close box lands at about 5 dp. Dropping the decoration entirely is
	## the same call `open_project_dialog.gd` made, for the same reason; each
	## window carries its own titled header inside the content, which does
	## scale, and `ok_button_text` gives the explicit way out.
	dlg.borderless = true
	## A rotation changes both the screen this fills and the scale it fills it
	## at. `phone_insets_changed` is the shell's own "the phone layout moved"
	## signal, already emitted by `_apply_phone_orientation()`.
	##
	## Guarded and self-disconnecting, because `browse_dialog.gd` (PH-06) is
	## the first caller that does **not** live for the session: it spawns per
	## pick and frees itself on close. This lambda is created in a `static`
	## function, so it has no owning instance for Godot to auto-disconnect it
	## from -- without the guard a rotation after the dialog closed would
	## touch a freed object, and without the release every browse would leave
	## a dead connection on the shell.
	var relay := func():
		if is_instance_valid(dlg) and dlg.visible:
			phone_present(dlg, host)
	host.phone_insets_changed.connect(relay)
	dlg.tree_exiting.connect(func():
		if host.phone_insets_changed.is_connected(relay):
			host.phone_insets_changed.disconnect(relay))
	return true

## Opens the window, phone-shaped. Returns **false** on desktop and tablet,
## where the caller should go on and `popup_centered()` as it always has --
## so a call site is two lines and carries no `is_phone()` branch of its own.
##
## It opens the window rather than only sizing it, and that is load-bearing
## rather than convenience. `AcceptDialog` lays its content child out from a
## resize *notification*; assigning `size` while the dialog is hidden and then
## calling `popup_centered()` produces no such notification, so the child keeps
## the rect it last had at its desktop size -- measured at 377 x 2602 inside a
## 393 x 852 window. The visible symptom is not a cropped window but a body
## that **overflows instead of scrolling**: a `ScrollContainer` handed 2 602 px
## of height has nothing to scroll, so the bottom two thirds of a form are
## simply unreachable. `child_controls_changed()` does not fix it, and neither
## does re-setting the child's rect afterwards -- the next layout pass puts it
## back. `Window.popup(rect)` is the engine's own sized-popup entry point: it
## sets position and size *as part of* showing the window, so the notification
## arrives and `_update_child_rects()` runs against the real size.
##
## Re-run on every open (and on rotation, via `phone_insets_changed`) because
## the viewport it measures changes with both.
static func phone_present(dlg: Window, host) -> bool:
	if host == null or not host.has_method("is_phone") or not host.is_phone():
		return false
	var screen: Vector2 = host.get_viewport_rect().size
	dlg.content_scale_mode = Window.CONTENT_SCALE_MODE_CANVAS_ITEMS
	dlg.content_scale_aspect = Window.CONTENT_SCALE_ASPECT_IGNORE
	dlg.content_scale_factor = host.phone_scale()
	## Both authored for desktop, and both would otherwise fight the fill:
	## `min_size` refuses a window narrower than 620-880 px, which every phone
	## in portrait is, and `max_size` -- which two of these three windows set,
	## precisely to stop `wrap_controls` running them off a 1080p screen --
	## caps the height at 700-760 and leaves a band of map showing under the
	## window. With `wrap_controls` off above, the cap has nothing left to
	## treat, so it goes rather than cropping the fill.
	dlg.min_size = Vector2i.ZERO
	dlg.max_size = Vector2i.ZERO
	## §13: "Bottom 26 px is the gesture inset -- no tappable target inside it.
	## Timeline and sheets stop above it." A window filling the whole screen put
	## its `AcceptDialog` OK button -- which on four of these windows is the only
	## way out -- squarely in it: measured 846 dp on an 864.6 dp screen, where
	## the inset begins at 838.6. Stopping the window above the inset is what
	## the canvas draws (the map keeps bleeding under it) and costs nothing but
	## the 26 dp the system was going to take anyway.
	var gesture := int(round(DccTheme.H_PHONE_GESTURE * host.phone_scale()))
	## `+ kb`: the on-screen keyboard draws over the frame instead of resizing
	## it (`dcc_shell.gd`'s own `_process()` comment), so a window sized only to
	## the gesture inset puts this dialog's OK/Cancel bar -- its one bottom-
	## docked control -- under the IME exactly as the shell's own docked chrome
	## would without `_phone_kb_height`. Read rather than re-polled: the shell
	## already owns the one `DisplayServer.virtual_keyboard_get_height()` poll
	## (polling a second time risks a second "not supported" warning on a
	## display with no IME feature), and `phone_insets_changed` -- which
	## `phone_window()`'s `relay` already re-runs this function from -- fires on
	## every change to it, keyboard included. `+`, not `max()`, to match how
	## `_apply_phone_nav_orientation()`'s own `gesture` and
	## `phone_content_insets()`'s own `bottom` already fold this height in.
	## Reached directly rather than through a new getter: `dcc_shell.gd` is a
	## concurrent lane's file this batch, so a `phone_kb_height()` accessor
	## belongs there next to `is_phone()`/`phone_scale()` -- which its own
	## comment already flags as read-only-by-convention -- once it is free to
	## edit again; this keeps that read to the one call site meanwhile.
	var kb := int(host._phone_kb_height) if host is DccShell else 0
	var target := Vector2i(int(screen.x), maxi(1, int(screen.y) - gesture - kb))
	## One pixel short on purpose -- `_floor_dialog_bar()` below restores it, and
	## that restore is the only thing that makes `AcceptDialog` re-lay its button
	## bar. See that function for the measurement.
	dlg.popup(Rect2i(Vector2i.ZERO, target - Vector2i(0, 1)))
	## `AcceptDialog` parents its whole button bar as an **internal** child, so
	## `DccShell.phone_fit()` -- which walks `get_children()` -- has never once
	## reached it. Measured 29 dp on every window whose only way out is that
	## button (`gen_info_dialog.gd`, `performance_window.gd`,
	## `world_data_window.gd`, the credits sheet), which is two thirds of §13's
	## floor on the one control that closes the window. Flooring it, and then
	## seating the bar that holds it, is `_floor_dialog_bar()` below -- it runs
	## after the `popup()` and not before, because **`Window.popup()` clears
	## `custom_minimum_size`** when it re-lays that bar on show.
	_floor_dialog_bar(dlg, target)
	oversample(dlg)
	return true

## **Flooring the button bar and *seating* it are two different jobs, and only
## the first was done.** `AcceptDialog::_update_child_rects()` puts the bar at
## `size.y - buttons_minsize.height - margin` and takes that minimum from the
## layout pass in progress -- the one `popup()` just ran, with the stock 29 dp
## buttons still in place. Raising `custom_minimum_size` afterwards therefore
## grows each button **downwards from a position computed for the old height**,
## through the window's bottom edge, where the subwindow clips it.
##
## Measured on a OnePlus 6T (1080 x 2340, `phone_scale` 2.748) -- the real
## handset, not a `SubViewport` harness: the amber Close border on World data,
## Gen info, the (since-deleted) Performance window and the credits sheet all ran
## window ending at 2269. **84 px of the 121 px the floor asks for: 5.31 mm of
## 7.65.** The glyph sat at 2245, the centre of the *full* 121 px box, which is
## what proved it was clipped rather than merely short. New World's
## Cancel/Create pair was the same defect at 78 px.
##
## `Window.child_controls_changed()` does **not** fix it, and that was tried on
## the device first: it defers to `Window::_update_window_size()`, which with
## `wrap_controls` off (which `phone_window()` sets, deliberately) finds the
## size unchanged and raises no notification, so `AcceptDialog` never re-lays.
## Measured after that attempt: still 82 px.
##
## **Three ways of asking `AcceptDialog` to re-lay were tried on the handset and
## all three measured identically**, which is what moved this from "find the
## right API" to "do the arithmetic here":
##
## - `Window.child_controls_changed()` -> 82 px. It defers to
##   `Window::_update_window_size()`, which with `wrap_controls` off (which
##   `phone_window()` sets, deliberately) finds the size unchanged and raises
##   nothing.
## - `size` assigned immediately after the floor -> 84 px.
##   `Control.custom_minimum_size` does not publish synchronously, it queues
##   `update_minimum_size()`, so a same-call relay is still told the stock size.
## - the same assignment via `set_deferred()` -> 84 px again. Queue order was the
##   wrong theory too.
##
## So the bar is seated **once**, by `popup()`, and nothing this function can
## reach makes it happen a second time. Fine: the geometry is fully known at this
## point and does not need the engine's help. `hbox.size.y` still holds the stock
## height here -- that staleness is the input, not the obstacle -- so the
## shortfall is `PHONE_TAP_MIN - hbox.size.y`, the bar moves up by it, and the
## content child above shrinks by the same amount so the two do not overlap.
##
## Everything is in the window's own content-scale units, which is why the
## 44 in `PHONE_TAP_MIN` can be compared with `hbox.size.y` directly.
## `ad.get_children()` skips internal children, so `bg_panel` and the button bar
## itself are not in that loop; the content child is the only thing it touches.
##
## Idempotent, and self-healing if a future engine version does relay: a second
## call finds `hbox.size.y` already at or above the floor and returns.
##
## Measured on a OnePlus 6T (1080 x 2340, `phone_scale` 2.748) -- the real
## handset, not a `SubViewport` harness. Before: the amber Close border on World
## data, Gen info, the (since-deleted) Performance window and the credits sheet
## a window ending at 2269, **84 px of the 121 px the floor asks for, 5.31 mm of
## 7.65**, with the glyph at 2245 -- the centre of the *full* 121 px box, which
## is what proved it was clipped rather than merely short. New World's
## Cancel/Create pair was the same defect at 78 px.
static func _floor_dialog_bar(dlg: Window, target: Vector2i) -> void:
	dlg.size = target
	if not (dlg is AcceptDialog):
		return
	var ad := dlg as AcceptDialog
	## `get_cancel_button()` is `ConfirmationDialog`'s, not `AcceptDialog`'s --
	## asked for by name rather than assumed, so a plain `AcceptDialog` does not
	## take a "method not found" here.
	var bar: Array[Button] = [ad.get_ok_button()]
	if ad.has_method("get_cancel_button"):
		bar.append(ad.call("get_cancel_button"))
	## An **untyped** loop element writes to a temporary copy of the vector and
	## is lost. That was `app.gd::_floor_prompt_buttons()`'s first trap; that
	## function was deleted on 2026-09-05 when `confirm_unsaved_world()` moved
	## to `modal_card()`, and the trap is recorded here because it applies
	## verbatim to this loop and to any other written against a button bar.
	for b: Button in bar:
		if b != null and b.visible:
			b.custom_minimum_size = Vector2(0.0, DccTheme.PHONE_TAP_MIN)
	var ok: Button = ad.get_ok_button()
	if ok == null or ok.get_parent() == null:
		return
	var hbox := ok.get_parent() as Control
	if hbox == null:
		return
	var short := float(DccTheme.PHONE_TAP_MIN) - hbox.size.y
	if short <= 0.5:
		return
	## **Plus a foot, because the bar had none.** Seating the 44 dp button
	## exactly where the 29 dp one ended still measured as clipped on the
	## handset (2144-2268 against a window whose own bottom border is 2266-2268):
	## `AcceptDialog` gives the bar no bottom margin at all, so the button's
	## border and the window's border were the same two pixels. 12 dp is the
	## shell's own standard inset -- `category()`'s `DccTheme.inset(12, 0, 12, 0)`
	## -- rather than a number chosen to make this screenshot look right.
	short += 12.0
	hbox.position.y -= short
	hbox.size.y = float(DccTheme.PHONE_TAP_MIN)
	for child in ad.get_children():
		var c := child as Control
		if c != null and c != hbox and c.visible:
			c.size.y = maxf(1.0, c.size.y - short)

## Re-applies the 44 dp button-bar floor to a phone dialog that is ALREADY open, after something other than
## `phone_present()` laid it out again. 2026-11-12, OUTSTANDING_WORK.md "Phone Close button is 29 px, under the 44 px
## floor": `AcceptDialog` resets its buttons' `custom_minimum_size` whenever its window is re-laid (measured on the
## Assistant sheet, `llm_assistant_window.gd::_relayout_phone()`'s one-pixel size nudge: the OK button's minimum went
## 44 -> 0 and the bar 44 -> 29 dp two frames after the floor was set), so a caller that nudges the size must call this
## afterwards. Idempotent, like `_floor_dialog_bar()` it wraps; a no-op off a phone dialog's own geometry.
static func reseat_dialog_bar(dlg: Window) -> void:
	_floor_dialog_bar(dlg, dlg.size)

## **A content scale does not scale the font raster, and this engine does not
## work it out on its own** (`GUI_GAP_REGISTER.md` HD-01). Everything above maps
## a desktop-authored composition onto 393 dp and lets the compositor do the
## rest -- true of geometry, false of type. Godot 4.5 introduced dynamic font
## oversampling and 4.7.1 has it on by default, but `Viewport.get_oversampling()`
## inside a `CONTENT_SCALE_MODE_CANVAS_ITEMS` sub-Window whose
## `content_scale_factor` is 3.664 returns **1.0**: the automatic value does not
## account for a Window's own content scale, so a 12 dp label is rasterised at
## 12 texels and the canvas transform magnifies that bitmap.
##
## Measured on this exact build rather than inferred from a version number, two
## windows drawing the same physical glyph height:
##   factor 3.664 / font 12 -> max adjacent-pixel |dLum| 0.2667, 0 hard edges
##   factor 1.000 / font 44 -> max 0.9843, 722 hard edges
## 0.2667 is 1/3.75: a resampled bitmap cannot produce a step steeper than its
## own magnification allows, which is what makes this a measurement rather than
## an impression. Turning `Viewport.oversampling` **off** changed nothing (the
## same 0.2667 to four places), so the boolean is not the lever.
## `oversampling_override` is -- with it the same window measures 0.9804 and 518
## hard edges, the native control's own numbers.
##
## **It has to be set once the window is in the tree.** Assigned in a
## constructor the property reads back the value and `get_oversampling()`
## ignores it; that was the first cut of this fix and it measured exactly as if
## absent. Hence a call at the end of `phone_present()`, after `popup()`, rather
## than beside `content_scale_factor` above -- and re-applied on every present,
## since a rotation re-enters that path.
##
## Read off the window rather than recomputed where it can be:
## `content_scale_factor` is a float32 property, so 1440/393 stores as
## 3.66412210464478 and not the 3.66412213740458 that was assigned, and the two
## must not disagree by that last ulp. `scale` is for the callers that have no
## such property to read -- an embedded `PopupMenu` is drawn inside its parent
## window's canvas and so inherits the parent's content scale without ever
## carrying it, and its own `content_scale_factor` reads a flat 1.0.
##
## **A resize clears it, and the value it reverts to is 1.0.** Measured, in
## isolation: set on a content-scaled `Window` the override survives eleven
## frames, a `popup()` and a hide/show cycle unchanged, and then reads back 1.0
## the frame after `size` is assigned -- reassigning `content_scale_factor`
## afterwards does not bring it back. That is the same trap the `AcceptDialog`
## button bar above already carries ("`Window.popup()` clears the value, because
## the bar is re-laid on show"), and it is why the first cut of this measured
## exactly as if it were absent: `phone_present()` sets it, and one of the
## layout passes that follow a fill-the-screen popup silently drops it. So it is
## re-applied from `size_changed` as well as set here, guarded by a meta flag
## because this is a `static` function with no owning instance for Godot to
## auto-disconnect -- the connection belongs to the window and dies with it, and
## the handler re-checks `is_instance_valid` regardless.
const _OVERSAMPLE_META := "_dcc_oversample"

## **A `ColorPickerButton`'s popup, scaled to the phone.** The popup is a
## `PopupPanel` -- a `Window`, not a `Control` -- so `DccShell.phone_fit()`'s
## walk never reached it, and on a phone every picker opened at its desktop
## 298 px: about 114 dp on a 1080 px handset, a third of the screen, with a
## hue strip too thin to hit (`_pickerpopup_probe.gd`, five of the six picker
## sites; the sixth, the biome table, carried its own copy of this fix).
##
## The factor is the phone scale **divided by whatever the popup's embedder
## already applies**. Today that divisor is 1.0 at every site, including the
## content-scaled roster and slicer windows: they do not embed sub-windows,
## so the popup is embedded in the main viewport and inherits none of their
## scale (measured, same probe -- 298 px there too). Walking to the real
## embedder rather than assuming it means a future window that does embed its
## popups gets 1.0 here instead of a doubled popup.
##
## `oversample()` for the reason it exists: a content-scaled window magnifies
## a font rasterised at its authored size, and the popup's hex field and
## labels would smear exactly as HD-01's windows did.
##
## Called from `phone_fit()`, which reaches every picker the shell builds.
## A no-op off the phone; a picker not yet in the tree is left alone rather
## than guessed at, and the walk re-fits it when it arrives.
static func phone_color_popup(pick: ColorPickerButton) -> void:
	if pick == null or not DccTheme.is_phone() or not pick.is_inside_tree():
		return
	var emb: Viewport = pick.get_viewport()
	while emb is Window and not (emb as Window).gui_embed_subwindows and emb.get_parent() != null:
		emb = emb.get_parent().get_viewport()
	var already := (emb as Window).content_scale_factor if emb is Window else 1.0
	var pop := pick.get_popup()
	pop.content_scale_factor = DccTheme.phone_scale() / maxf(0.0001, already)
	oversample(pop, pop.content_scale_factor)

## Meta key marking a `ColorPickerButton` already upgraded by the confirmable
## picker, so a second call does not double-wire its signals.
const _CONFIRM_META := "_dcc_confirmable_color"

## **Upgrades a `ColorPickerButton` in place into a select-and-confirm picker**
## (milestone A of the editing-tools plan; modelled on Photoshop's picker).
##
## Godot's stock popup has no OK or Cancel: Escape or an outside click closes it
## but KEEPS the change the live preview already applied, nothing shows what the
## colour was, and the user cannot back out of a mis-drag. This helper makes the
## popup remember the colour it OPENED with, shows a "was / now" swatch pair,
## adds Cancel and OK buttons under the picker, and treats every close that is
## not OK (Cancel, Escape, outside click) as a cancel.
##
## **Live preview is unchanged**: the call site keeps its own `color_changed`
## wiring and it keeps firing while the user drags. On a cancel the helper sets
## `pick.color` back to the opening colour AND calls `on_revert.call(old)` --
## assigning `ColorPickerButton.color` does not emit `color_changed`, so without
## the explicit callback the engine and the map would stay on the abandoned
## colour. `on_revert` should therefore be the same write the live handler does
## (the opening colour passed through it), never a different path.
##
## The picker is wrapped in a `VBoxContainer` inside the popup (the popup is a
## `PopupPanel` whose only child was the `ColorPicker`), so the popup's own
## minimum size grows to hold the extra rows. `phone_color_popup()` scales the
## popup `Window` as a whole and so scales these rows with it; buttons keep the
## 44 px floor on touch.
##
## Call it once per picker, right after creating it and BEFORE connecting a
## `popup_closed` handler that re-renders: this helper's revert must run first
## so that handler sees the reverted colour. Safe to call twice (meta-guarded).
##
## **Optional undo-history hooks** (Ruling BY item 2, `shell/look_history.gd`):
## `on_open` (no arguments) runs when the popup opens, BEFORE any live tick, so a
## caller can snapshot the state the dialog will change; `on_commit` (no
## arguments) runs once on OK when the colour actually differs from the opening
## one. Cancel, Escape and an outside click call neither `on_commit` nor push
## anything -- the revert above already put the state back. The live
## `color_changed` ticks never reach either hook, so a drag is one entry, not
## one per tick.
##
## **Print-gamut warning** (ET-E3, `_print_gamut_row`): beside "now", a warning
## glyph and a clickable nearest-printable swatch appear while the colour is
## outside the engine's CMYK gamut. Shown only when the `EngineBridge` answered
## `color_print_gamut` with a non-empty dictionary; with no bridge, no binding
## or no profile nothing is drawn.
static func confirmable_color(pick: ColorPickerButton, on_revert: Callable,
		on_open: Callable = Callable(), on_commit: Callable = Callable()) -> void:
	if pick == null or pick.has_meta(_CONFIRM_META):
		return
	pick.set_meta(_CONFIRM_META, true)
	var pop := pick.get_popup()
	var picker := pick.get_picker()
	## `old` is the opening colour; `ok` is set by the OK button so the close
	## that follows it is not mistaken for a cancel; `open` stops a stray second
	## `popup_closed` from reverting twice.
	var st := {"old": pick.color, "ok": false, "open": false}

	var vb := VBoxContainer.new()
	vb.add_theme_constant_override("separation", 6)
	var par := picker.get_parent()
	if par != null:
		par.remove_child(picker)
	vb.add_child(picker)
	pop.add_child(vb)

	var cmp := HBoxContainer.new()
	cmp.add_theme_constant_override("separation", 6)
	cmp.alignment = BoxContainer.ALIGNMENT_CENTER
	vb.add_child(cmp)
	cmp.add_child(DccTheme.mono_label("was", "text_dim", DccTheme.FS_SMALL))
	var was := ColorRect.new()
	was.custom_minimum_size = Vector2(56, 24)
	cmp.add_child(was)
	var now := ColorRect.new()
	now.custom_minimum_size = Vector2(56, 24)
	cmp.add_child(now)
	cmp.add_child(DccTheme.mono_label("now", "text_dim", DccTheme.FS_SMALL))
	## ET-E3's print-gamut warning: a glyph plus a clickable nearest-printable
	## swatch, built hidden and shown only by `_print_gamut_refresh` when the
	## bridge answered (a non-empty dictionary) AND said out of gamut.
	var gam := _print_gamut_row(pick)
	cmp.add_child(gam)

	var btns := HBoxContainer.new()
	btns.add_theme_constant_override("separation", 8)
	vb.add_child(btns)
	var floor_h := 44.0 if DccTheme.is_touch() else 0.0
	var cancel := action(btns, "Cancel", func(): pop.hide())
	var okb := action(btns, "OK", func():
		st["ok"] = true
		pop.hide(), true)
	for b in [cancel, okb]:
		(b as Button).size_flags_horizontal = Control.SIZE_EXPAND_FILL
		(b as Button).custom_minimum_size.y = maxf((b as Button).custom_minimum_size.y, floor_h)

	## Colour-editing follow-up (2026-11-23): Godot opens the popup flush against the window's bottom edge
	## when it does not fit under the button, which put OK and Cancel on the edge itself. One frame after
	## it opens, lift it to leave `POPUP_EDGE_MARGIN` px (`_lift_popup_off_edge`).
	pop.about_to_popup.connect(func(): _lift_popup_off_edge.call_deferred(pop, pick))
	pop.about_to_popup.connect(func():
		st["old"] = pick.color
		st["ok"] = false
		st["open"] = true
		was.color = pick.color
		now.color = pick.color
		gam.set_meta(_GAMUT_BRIDGE_META, _print_gamut_bridge(pick))
		_print_gamut_refresh(gam, pick.color)
		if on_open.is_valid():
			on_open.call())
	pick.color_changed.connect(func(c: Color):
		now.color = c
		_print_gamut_refresh(gam, c))
	var cancel_close := func():
		if not st["open"]:
			return
		st["open"] = false
		var old: Color = st["old"]
		if st["ok"] and pick.color != old and on_commit.is_valid():
			on_commit.call()
		if st["ok"] or pick.color == old:
			return
		pick.color = old
		now.color = old
		_print_gamut_refresh(gam, old)
		if on_revert.is_valid():
			on_revert.call(old)
	pick.popup_closed.connect(cancel_close)
	## A click outside the popup that lands on something that rebuilds the owner
	## (measured: the right dock's `_rebuild()`) frees the picker with its popup
	## while it is still open, and a freed `PopupPanel` never emits
	## `popup_closed` -- so the abandoned colour would stay. Reverting on the
	## way out of the tree closes that hole.
	pick.tree_exiting.connect(cancel_close)

## Gap kept between an embedded popup and the bottom of the window that embeds it (a labelled
## judgement: the 8 px spacing step of `DccTheme`; the popup's own rows are 44 px on touch).
const POPUP_EDGE_MARGIN := 8

## Moves an embedded popup up until its bottom is `POPUP_EDGE_MARGIN` above the embedder's bottom
## edge, never past the top. Godot's own clamp leaves it exactly on the edge. Must never move a popup
## that already clears the margin, nor a popup that is not embedded (a native window places itself).
static func _lift_popup_off_edge(pop: Window, host: Control) -> void:
	if pop == null or not is_instance_valid(pop) or not is_instance_valid(host) or not pop.visible or not pop.is_embedded():
		return
	## The viewport that embeds the popup: the nearest one up the tree that embeds sub-windows (the same
	## walk `phone_color_popup` does; `Window.get_embedder()` is not bound).
	var emb: Viewport = host.get_viewport()
	while emb is Window and not (emb as Window).gui_embed_subwindows and emb.get_parent() != null:
		emb = emb.get_parent().get_viewport()
	var bottom := emb.get_visible_rect().size.y
	var over := float(pop.position.y + pop.size.y) - (bottom - POPUP_EDGE_MARGIN)
	if over > 0.0:
		pop.position.y = maxi(POPUP_EDGE_MARGIN, int(pop.position.y - over))

## Meta on the print-gamut row holding the `EngineBridge` found when the popup
## opened (or null), so a drag does not walk the tree on every tick.
const _GAMUT_BRIDGE_META := "_dcc_gamut_bridge"
## Meta on the print-gamut row holding the last `nearest` colour, read by the
## swatch's press handler.
const _GAMUT_NEAREST_META := "_dcc_gamut_nearest"

## The `EngineBridge` that answers `color_print_gamut`, found by the node name
## `app.gd` gives it (`"EngineBridge"`), or null: outside the app (a probe, a
## tool scene) or against a bridge without the method. Null means "not
## checked", and the row stays hidden -- never "in gamut".
static func _print_gamut_bridge(n: Node) -> Node:
	if n == null or not n.is_inside_tree():
		return null
	var b := n.get_tree().root.find_child("EngineBridge", true, false)
	return b if b != null and b.has_method("color_print_gamut") else null

## ET-E3's print-gamut row for `confirmable_color`'s was/now line (PhotoCraft's
## picker pattern, `EDITING_TOOLS_SCOPE.md` ET-E3): a warning glyph plus a
## swatch of the nearest printable colour. Pressing the swatch sets the picker
## to that colour and emits `color_changed`, so the call site's live handler
## applies it exactly as a drag would (assigning `color` alone emits nothing --
## see `confirmable_color`'s own doc). Built hidden; `_print_gamut_refresh`
## alone shows it. No CMYK sliders: Godot 4.7's `ColorPicker` has no CMYK mode.
static func _print_gamut_row(pick: ColorPickerButton) -> HBoxContainer:
	var gam := HBoxContainer.new()
	gam.name = "PrintGamut"
	gam.add_theme_constant_override("separation", 4)
	gam.visible = false
	var glyph := DccTheme.label(DccIcons.SYMBOLS["warn_tri"], "warn", DccTheme.FS_SMALL)
	glyph.name = "PrintGamutGlyph"
	glyph.mouse_filter = Control.MOUSE_FILTER_PASS  ## so its tooltip shows
	gam.add_child(glyph)
	var sw := Button.new()
	sw.name = "PrintGamutNearest"
	sw.focus_mode = Control.FOCUS_NONE
	## 56 x 24 is the was/now swatches' own size; on touch both axes take the
	## 44 px floor the OK/Cancel buttons above use (a tappable target, not a
	## readout).
	var touch := 44.0 if DccTheme.is_touch() else 0.0
	sw.custom_minimum_size = Vector2(maxf(56.0, touch), maxf(24.0, touch))
	gam.add_child(sw)
	sw.pressed.connect(func():
		if not gam.has_meta(_GAMUT_NEAREST_META):
			return
		var c: Color = gam.get_meta(_GAMUT_NEAREST_META)
		pick.color = c
		pick.color_changed.emit(c))
	return gam

## Asks the bridge cached on `gam` about `c` and shows the row only when it
## answered (a non-empty dictionary carrying `in_gamut`) with `in_gamut ==
## false`. An empty answer -- no bridge, no binding, no CMYK profile -- hides
## it: "not checked" is never drawn as a pass or a warning.
static func _print_gamut_refresh(gam: HBoxContainer, c: Color) -> void:
	if gam == null or not is_instance_valid(gam):
		return
	## `has_meta` first: `set_meta(key, null)` REMOVES the key, and `get_meta`
	## with a null default still logs "no meta" (measured, this probe's run).
	var b = gam.get_meta(_GAMUT_BRIDGE_META) if gam.has_meta(_GAMUT_BRIDGE_META) else null
	var d: Dictionary = {}
	if b != null and is_instance_valid(b):
		d = b.color_print_gamut(c)
	if not d.has("in_gamut") or bool(d["in_gamut"]) or not d.has("nearest") or not d.has("delta_e"):
		gam.visible = false
		gam.remove_meta(_GAMUT_NEAREST_META)
		return
	var near: Color = d["nearest"]
	gam.set_meta(_GAMUT_NEAREST_META, near)
	var sw := gam.get_node("PrintGamutNearest") as Button
	var box := StyleBoxFlat.new()
	box.bg_color = near
	for st in ["normal", "hover", "pressed", "focus"]:
		sw.add_theme_stylebox_override(st, box)
	## `source` names what answered; the Rust side documents both values.
	var src := "the app's own CMYK profile"
	match String(d.get("source", "")):
		"own_icc":
			src = "a general colour profile for coated paper, not that of a printer"
		"generic":
			src = "a generic analytic CMYK approximation, not a press profile"
	var tip := "Outside the print gamut (ΔE00 %.1f against %s).\nClick the swatch to use the nearest printable colour." \
		% [float(d["delta_e"]), src]
	sw.tooltip_text = tip
	(gam.get_node("PrintGamutGlyph") as Label).tooltip_text = tip
	gam.visible = true

## Raises `w`'s `oversampling_override` to `scale` (default: its own content
## scale factor) so text stays sharp on a content-scaled popup, and keeps it
## after resizes via [`_reoversample`]. No-op at scale <= 1 or null.
static func oversample(w: Window, scale: float = 0.0) -> void:
	if w == null:
		return
	if scale <= 0.0:
		scale = w.content_scale_factor
	if scale <= 1.0:
		return
	w.set_meta(_OVERSAMPLE_META, scale)
	w.oversampling_override = scale
	if not w.size_changed.is_connected(_reoversample):
		w.size_changed.connect(_reoversample.bind(w))

## `size_changed` handler: re-applies the stored [`_OVERSAMPLE_META`] value
## after a resize.
static func _reoversample(w: Window) -> void:
	if is_instance_valid(w) and w.has_meta(_OVERSAMPLE_META):
		w.oversampling_override = float(w.get_meta(_OVERSAMPLE_META))

## The header a borderless phone window draws in place of the title bar it
## gave up: the canvas's 56 dp app-bar row, in dp because the window that
## hosts it is content-scaled. Returns the title `Label` so a window whose
## title tracks its subject can keep writing to it.
static func phone_head(parent: Control, title: String, subtitle: String) -> Label:
	var wrap := PanelContainer.new()
	wrap.add_theme_stylebox_override("panel", DccTheme.panel("panel", {"bottom": 1}))
	## 44 dp of keep-clear above the 56 dp bar. §13, verbatim: "Top 44 px is a
	## keep-clear safe area: status glyphs only… Nothing is centred there." A
	## full-bleed phone window starts at y = 0, so until 2026-08-25 every one of
	## these headers put its title **20 dp up inside the punch-hole lane** --
	## measured on the OnePlus 12 capture, `ASSET LIBRARY` with its cap height
	## at 20 dp and `WORLD DATA` at 28. `DccShell` reserves this for its own app
	## bar and no window ever did.
	wrap.custom_minimum_size.y = DccTheme.H_PHONE_TOP_SAFE + 56
	var m := MarginContainer.new()
	m.add_theme_constant_override("margin_left", 16)
	m.add_theme_constant_override("margin_right", 16)
	m.add_theme_constant_override("margin_top", DccTheme.H_PHONE_TOP_SAFE)
	wrap.add_child(m)
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 2)
	col.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	m.add_child(col)
	var t := DccTheme.mono_label(title.to_upper(), "text_bright", 12, 3, true)
	col.add_child(t)
	if subtitle != "":
		var sub := DccTheme.mono_label(subtitle, "text_faint", 9, 1)
		## **Clipped, because a subtitle here is often a path.**
		## `phone_project_picker.gd` passes the projects root, and on Android
		## that is an absolute app-private path -- measured on the OnePlus 6T,
		## `worlds on this device · /data/data/org.cartalith.walkingskeleton/…`
		## ran straight off the right edge of the screen with no ellipsis,
		## because a `Label` in a `MarginContainer` grows past its parent
		## rather than truncating. One line, clipped, with the tail cut: a
		## header is a header, not a place to read a filesystem path.
		sub.clip_text = true
		sub.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		sub.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		col.add_child(sub)
	parent.add_child(wrap)
	parent.move_child(wrap, 0)
	return t

## Adds an empty `MarginContainer` with the given pixel margins to `parent` and
## returns it so the caller can add its own child to it.
static func pad(parent: Control, l: int, t: int, r: int, b: int) -> MarginContainer:
	var m := MarginContainer.new()
	m.add_theme_constant_override("margin_left", l)
	m.add_theme_constant_override("margin_top", t)
	m.add_theme_constant_override("margin_right", r)
	m.add_theme_constant_override("margin_bottom", b)
	parent.add_child(m)
	return m

# ---------------------------------------------------------------------------
# Grading a window against the phone protocol -- and the two helpers that make
# a call site pass it by construction
#
# Reaching the phone correctly was three calls spread across build time and
# open time: `phone_window()` before the body, `DccShell.phone_fit(dlg, 1.0)`
# after it, `phone_present()` instead of `popup_centered()`. A call site can
# complete none of them, some of them, or -- twice in this tree -- the WRONG
# ones: `vault_window.gd::_compare_dialog` and `::_preview_dialog` both call
# `phone_fit()` without `phone_window()`, so the fit they perform is wrong
# rather than absent, and nothing caught it.
#
# **The rule encoded below is deliberately NOT "all three calls ran".** It is
# the three things a hand can feel, measured off the drawn window:
#
#   1. phone-SHAPED     -- `wrap_controls` off and the unscaled title bar gone
#                          (what `phone_window()` does)
#   2. phone-PRESENTED  -- filling the screen above the gesture inset, at the
#                          handset content scale, with the desktop
#                          `min_size`/`max_size` cleared (what
#                          `phone_present()` does)
#   3. every tappable control at or above §13's 44 dp floor **and inside the
#      window's own client rect**
#
# Stating (3) as the floor rather than as "`phone_fit()` ran" is the whole
# reason this grades correctly, and it is why `modal_present()` can go on
# skipping `phone_fit()`: a `modal_card()`'s buttons are floored at
# construction by `_modal_btn()`, so the card clears the floor by a different
# route. A conformance check written against the call list would have failed
# the one path that is already right.
#
# `_phoneproto_probe.gd` is the proof this discriminates: it builds one
# specimen per known-bad shape found in the census and asserts each is graded
# `fails:` before asserting the two helpers below are graded `ok`.
# ---------------------------------------------------------------------------

## `DccShell.phone_fit()`'s own idempotence flag, by its literal name. Read
## here only to report *how* a window got its tap floor -- never to decide
## whether it has one. The probe checks the literal still matches by calling
## `phone_fit()` and watching the flag appear, not by comparing it against the
## constant it was copied from.
const PHONE_FIT_META := "_phone_fitted"

## Every tappable descendant, INCLUDING internal children. `get_children()`
## skips `AcceptDialog`'s own button bar, which is exactly how a shipped OK
## button stayed 29 dp through four windows.
static func _tappables(n: Node, out: Array, fitted: Array) -> void:
	for c in n.get_children(true):
		if c is Control and (c as Control).has_meta(PHONE_FIT_META):
			fitted.append(c)
		if c is BaseButton or c is LineEdit or c is SpinBox or c is TextEdit:
			out.append(c)
		_tappables(c, out, fitted)

## Grades an **open, laid-out** window against the three points above.
##
## `verdict` is `desktop` when the host is not a phone (there is nothing to
## grade), `gone` when the window has been freed, `ok`, or `fails:` followed by
## the failing legs -- `shape`, `present`, `tap` -- comma separated.
##
## `backwards` is the partly-right case the census found and the reason this
## function exists: `phone_fit()` ran but the window was never phone-shaped.
static func phone_protocol_grade(dlg: Window, host) -> Dictionary:
	var out := {"verdict": "desktop", "shaped": false, "presented": false,
		"tap_ok": false, "fit_ran": false, "backwards": false,
		"worst": 0.0, "worst_name": "", "offscreen": 0, "tappables": 0}
	if dlg == null or not is_instance_valid(dlg):
		out["verdict"] = "gone"
		return out
	if host == null or not host.has_method("is_phone") or not host.is_phone():
		return out

	## Both halves, because either alone has another explanation: `modal_card()`
	## sets `borderless` on every platform, and a caller can turn
	## `wrap_controls` off by hand for the growth bug without ever meeting the
	## phone. Only the pair is `phone_window()`'s signature.
	out["shaped"] = (not dlg.wrap_controls) and dlg.borderless

	var scale: float = host.phone_scale()
	var screen: Vector2 = host.get_viewport_rect().size
	var gesture := int(round(DccTheme.H_PHONE_GESTURE * scale))
	## `- kb`: mirrors `phone_present()`'s own target-size formula. Left out
	## once, this grader reported a correctly-presented dialog as broken the
	## moment the IME was up -- found by an adversarial verifier, not by a
	## device report; the only two callers today (`_phoneproto_probe.gd`,
	## `_vfyproto_probe.gd`) run at kb=0, so it was latent, not yet observed.
	var kb := int(host._phone_kb_height) if host is DccShell else 0
	out["presented"] = dlg.position == Vector2i.ZERO \
		and dlg.size.x == int(screen.x) \
		and dlg.size.y == maxi(1, int(screen.y) - gesture - kb) \
		and absf(dlg.content_scale_factor - scale) < 0.001 \
		and dlg.min_size == Vector2i.ZERO and dlg.max_size == Vector2i.ZERO

	## The window's own client rect, in the CONTENT units its children are laid
	## out in -- `Window.size` is physical and `content_scale_factor` divides
	## it. `get_global_rect()` is unclipped, so a window that popped wider than
	## the viewport would otherwise report every control "shown" while it sits
	## off the screen.
	var csf := maxf(0.001, dlg.content_scale_factor)
	var client := Rect2(Vector2.ZERO, Vector2(dlg.size) / csf)
	var tapped: Array = []
	var fitted: Array = []
	_tappables(dlg, tapped, fitted)
	out["fit_ran"] = not fitted.is_empty()
	out["backwards"] = bool(out["fit_ran"]) and not bool(out["shaped"])
	var worst := 1e9
	var worst_name := ""
	var off := 0
	var seen := 0
	for c in tapped:
		var ctl := c as Control
		if ctl == null or not ctl.is_visible_in_tree():
			continue
		seen += 1
		if ctl.size.y < worst:
			worst = ctl.size.y
			worst_name = String(ctl.name)
			if ctl is Button and (ctl as Button).text != "":
				worst_name = (ctl as Button).text
		if not client.encloses(ctl.get_global_rect()):
			off += 1
	out["tappables"] = seen
	out["offscreen"] = off
	out["worst"] = 0.0 if worst > 1e8 else worst
	out["worst_name"] = worst_name
	## No tappable control at all is not a pass by default -- it means the
	## window was measured before it laid out, which is a probe defect and must
	## not read as conformance.
	out["tap_ok"] = seen > 0 and worst >= float(DccTheme.PHONE_TAP_MIN) and off == 0

	if bool(out["shaped"]) and bool(out["presented"]) and bool(out["tap_ok"]):
		out["verdict"] = "ok"
	else:
		var miss := PackedStringArray()
		if not bool(out["shaped"]):
			miss.append("shape")
		if not bool(out["presented"]):
			miss.append("present")
		if not bool(out["tap_ok"]):
			miss.append("tap")
		out["verdict"] = "fails:" + ",".join(miss)
	return out

## One line for a log. `phone_protocol_grade()` returns the numbers; this is
## the only place they are formatted, so a probe and a future call site cannot
## disagree about what a grade reads like.
static func phone_protocol_line(tag: String, g: Dictionary) -> String:
	return "%-26s %-22s shaped=%d present=%d tap=%d fit_ran=%d backwards=%d worst=%.0fdp(%s) off=%d n=%d" % [
		tag, String(g.get("verdict", "?")), int(bool(g.get("shaped", false))),
		int(bool(g.get("presented", false))), int(bool(g.get("tap_ok", false))),
		int(bool(g.get("fit_ran", false))), int(bool(g.get("backwards", false))),
		float(g.get("worst", 0.0)), String(g.get("worst_name", "")),
		int(g.get("offscreen", 0)), int(g.get("tappables", 0))]

## Frees the dialog once, on either answer, and runs the caller's callback
## after it -- the shape all six text-only sites write out by hand, three of
## them with a subtly different one (`visibility_changed`, a bare `queue_free`
## bind, a `confirmed` that frees only on the success branch).
static func _wire_dismiss(dlg: AcceptDialog, on_confirm: Callable,
		on_cancel: Callable) -> void:
	var dismiss := func():
		if is_instance_valid(dlg) and not dlg.is_queued_for_deletion():
			dlg.queue_free()
	dlg.confirmed.connect(func():
		dismiss.call()
		if on_confirm.is_valid():
			on_confirm.call())
	dlg.canceled.connect(func():
		dismiss.call()
		if on_cancel.is_valid():
			on_cancel.call())

## The borderless phone body a `phone_window()`ed dialog needs: the header it
## traded its title bar for, and a scroller under it. Returns the column a
## caller fills.
##
## The scroller's horizontal axis is DISABLED, which folds its child's minimum
## width into its own -- right here, because a 393 dp column is the whole width
## there is, and the column below it is the only sibling, so there is nothing
## beside it to overflow.
static func _phone_dialog_body(dlg: AcceptDialog, title: String) -> VBoxContainer:
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 0)
	dlg.add_child(col)
	phone_head(col, title, "")
	var m := pad(col, 16, 14, 16, 14)
	m.size_flags_vertical = Control.SIZE_EXPAND_FILL
	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	m.add_child(scroll)
	var inner := VBoxContainer.new()
	inner.add_theme_constant_override("separation", 8)
	inner.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(inner)
	return inner

## **Where a new EXCLUSIVE dialog must be added so it can open on top of another exclusive one.**
##
## The engine allows one exclusive child per transient parent window ("Attempting to make child window
## exclusive, but the parent window already has another exclusive child", Pad logcat 2026-11-09). A dialog
## added to `app` has the root window as its transient parent, so while ANY exclusive embedded dialog is
## showing (the Assistant settings window, the phone's assistant sheet, a faction roster, a place editor)
## a second one -- the consent card most of all, which Refresh and Send open from inside those windows -- is
## refused: it never appears and the first stays up. The owner reported it as the assistant "not working".
## The cure the engine intends is nesting: a dialog added under the exclusive window is that window's own
## exclusive child. This returns that window when one is showing (the innermost, if several are stacked),
## else `host` unchanged -- so every caller that has no dialog open behaves exactly as before. Only an
## EMBEDDED exclusive window counts: a native pop-out is `PopoutHost.dialog_host()`'s concern, and nesting
## under a native window would clip the dialog to it.
##
## MUST NEVER: return a hidden window, the window being created (it is not visible yet, and the caller
## adds it after this), a window outside `host`'s own viewport (its transient parent would be another
## window's), or null when `host` is non-null.
static func stack_host(host: Node) -> Node:
	if host == null or not host.is_inside_tree():
		return host
	var vp := host.get_viewport()
	if vp == null:
		return host
	## The window `host`'s dialogs are drawn in. A dialog inside a native pop-out is embedded too, but in the pop-out: until
	## 2026-12-23 the main window's exit question was put in there.
	var emb := vp
	while emb is Window and not (emb as Window).gui_embed_subwindows and emb.get_parent() != null:
		emb = emb.get_parent().get_viewport()
	var here := emb.get_embedded_subwindows()
	var top: Window = null
	for w in vp.find_children("*", "Window", true, false):
		var win := w as Window
		if win == null or not win.visible or not win.exclusive or not here.has(win):
			continue
		## The innermost: a candidate that sits inside the current best replaces it.
		if top == null or top.is_ancestor_of(win):
			top = win
	return host if top == null else top

## **Opens a long-lived exclusive window (`AcceptDialog` the shell built once) over whatever exclusive
## window is already showing.** The persistent twin of `stack_host()`: such a window cannot be built under
## the right parent at show time, so it is moved. Before it is shown, `win` is re-parented to `stack_host(
## home)`: under the showing exclusive window if there is one (the phone's assistant sheet when its gear is
## pressed), else back under `home`. Without it the engine refuses the second exclusive window ("already has
## another exclusive child", reproduced on the phone form by `_asstfix_probe.gd`, 2026-11-09) and the
## settings window never opened from the sheet. `win` must be hidden; a visible window is left where it is.
## MUST NEVER: re-parent a visible window, nest a window under itself or under one of its own descendants.
static func reparent_over(win: Window, home: Node) -> void:
	if win == null or win.visible or home == null:
		return
	var target := stack_host(home)
	if target == win or win.is_ancestor_of(target):
		target = home
	if win.get_parent() != target:
		if win.get_parent() != null:
			win.get_parent().remove_child(win)
		target.add_child(win)

## The text-only confirmation, protocol-complete.
##
## Six sites in this shell hand-build exactly this shape and **not one of the
## six reaches the phone at all**: `faction_roster_window.gd::_confirm_remove`,
## `place_editor_window.gd::confirm_delete`, `right_dock.gd::_confirm_revert`,
## `civilization_workspace.gd::_confirm_destructive` and `::_tl_show_confirm`,
## `world_workspace.gd::_ask_before_regenerate` (the last moved to `app.gd::_confirm`'s
## `modal_card()` on 2026-12-08, the form the New-world route's own discard
## question already used, after the phone drew it with no buttons on screen).
##
## Still a stock `ConfirmationDialog` and not a `modal_card()`, deliberately.
## `menus.gd::_open_pack_metadata`'s own audit note settles that question for
## this shell: converting OS chrome to the card "changes what a user sees,
## which is an owner call, not an audit's". Nothing here changes what a
## **desktop** user sees; the phone body is the defect being fixed.
##
## Two traps a hand-written call site cannot see, both absorbed here:
##   * `phone_window()` assigns `ok_button_text = "Close"`, which is right for
##     a one-way window and wrong for a two-way question -- so `ok_text` is
##     written AFTER it, never before. Every one of the six names its answer
##     ("Remove", "Delete", "Revert", "Overwrite"), and that wording rule is
##     the first thing a naive conversion loses.
##   * `phone_window()` drops the decoration, taking the OS title bar and with
##     it `title`. On a phone the question therefore carries its own
##     `phone_head()`; on desktop it is the stock `dialog_text` path, which wraps
##     the question at `width` since 2026-12-07 (see the body).
static func confirm(host: Node, title: String, text: String, ok_text: String,
		on_confirm: Callable, on_cancel: Callable = Callable(),
		width: int = 380) -> ConfirmationDialog:
	var dlg := ConfirmationDialog.new()
	dlg.title = title
	var phone := phone_window(dlg, host)
	dlg.ok_button_text = ok_text
	if phone:
		modal_prose(_phone_dialog_body(dlg, title), text)
	else:
		dlg.dialog_text = text
		dlg.min_size = Vector2i(width, 0)
		## The question wraps at the dialog's width and the dialog grows down to hold it. Until 2026-12-07 a sentence
		## wider than `width` ran off the right edge unwrapped (`phone_window` switches `wrap_controls` off, so the
		## dialog did not grow either): the Label manager's mixed Delete lost the sentence naming the labels it leaves
		## alone (`docs/evidence/label-manager-verify-2026-12-07/`, D6). A question that fits one line is laid out as
		## before: same width, one line, the same height.
		dlg.dialog_autowrap = true
		dlg.wrap_controls = true
	stack_host(host).add_child(dlg)
	_wire_dismiss(dlg, on_confirm, on_cancel)
	if phone and host.has_method("phone_fit"):
		host.phone_fit(dlg, 1.0)
	if not phone_present(dlg, host):
		## Ruling EA item 11: `present()` is `popup_centered()` unless `host` is a native pop-out, where it
		## opens inside it or, if it would not fit, on its monitor (`popout_host.gd`).
		PopoutHost.present(dlg, host, Vector2i(width, 0))
	return dlg

## The one-field prompt, protocol-complete. Three sites hand-build it and none
## of the three reaches the phone: `journey_planner_view.gd::_save_journey` and
## `::_capture_preset`, `cartography_workspace.gd::_prompt_label_name`.
##
## Returns `{"dialog", "field", "body"}`. `body` is handed back rather than
## kept private because two of the three sites append a row this helper has no
## business knowing about -- a live name-clash warning, a persistence note --
## and a helper that made them give those up would not be adopted.
##
## `on_submit` receives the **trimmed** text and runs only when it is not
## empty, which is what all three sites already do by hand. Enter in the field
## commits, which two of the three had and one did not. `allow_empty` hands an
## empty answer on too, for a caller whose engine says why it is refused.
static func prompt(host: Node, title: String, field_label: String,
		initial: String, ok_text: String, on_submit: Callable,
		hint: String = "", width: int = 360, allow_empty: bool = false) -> Dictionary:
	var dlg := ConfirmationDialog.new()
	dlg.title = title
	var phone := phone_window(dlg, host)
	dlg.ok_button_text = ok_text
	var body: VBoxContainer
	if phone:
		body = _phone_dialog_body(dlg, title)
	else:
		body = VBoxContainer.new()
		body.add_theme_constant_override("separation", 6)
		dlg.add_child(body)
		dlg.min_size = Vector2i(width, 0)
		dlg.wrap_controls = true   # as `confirm()`: it was Godot's 100 px high whatever it held, and cut the button row off below
	if field_label != "":
		body.add_child(DccTheme.label(field_label, "text_dim", DccTheme.FS_SMALL))
	var le := LineEdit.new()
	le.text = initial
	le.select_all_on_focus = true
	well(le)
	body.add_child(le)
	if hint != "":
		note(body, hint)
	stack_host(host).add_child(dlg)

	var submit := func():
		var typed := le.text.strip_edges()
		if is_instance_valid(dlg) and not dlg.is_queued_for_deletion():
			dlg.hide()
			dlg.queue_free()
		if (typed != "" or allow_empty) and on_submit.is_valid():
			on_submit.call(typed)
	dlg.confirmed.connect(submit)
	## A focused `LineEdit` consumes Enter before the dialog's own default
	## button ever sees it -- the same reason `modal_choices()` stamps
	## `MODAL_DEFAULT_META` for a card with a field in it.
	le.text_submitted.connect(func(_t: String): submit.call())
	dlg.canceled.connect(func():
		if is_instance_valid(dlg) and not dlg.is_queued_for_deletion():
			dlg.queue_free())

	if phone and host.has_method("phone_fit"):
		host.phone_fit(dlg, 1.0)
	if not phone_present(dlg, host):
		PopoutHost.present(dlg, host, Vector2i(width, 0))
		_fit_card_height(dlg)
	le.grab_focus.call_deferred()
	return {"dialog": dlg, "field": le, "body": body}

## **A prompt-shaped dialog whose body the caller fills** (no text field, no submit wiring): the same skeleton as
## `prompt()` -- a `ConfirmationDialog` with the phone sheet body or the desktop `VBoxContainer`, added under
## `stack_host(host)` -- for a body that is not one line of text (the folder tree of `VaultFolderPick.ask_move`).
## The caller connects `confirmed` / `canceled` and then calls `present_custom_dialog(result)`, which is separate
## so the body is built before the window is sized and shown. Returns `{"dialog", "body", "phone", "host", "width"}`.
## MUST NEVER: show the dialog itself, or free it (the caller owns both).
static func custom_dialog(host: Node, title: String, ok_text: String, width: int = 360) -> Dictionary:
	var dlg := ConfirmationDialog.new()
	dlg.title = title
	var phone := phone_window(dlg, host)
	dlg.ok_button_text = ok_text
	var body: VBoxContainer
	if phone:
		body = _phone_dialog_body(dlg, title)
	else:
		body = VBoxContainer.new()
		body.add_theme_constant_override("separation", 6)
		dlg.add_child(body)
		dlg.min_size = Vector2i(width, 0)
	stack_host(host).add_child(dlg)
	return {"dialog": dlg, "body": body, "phone": phone, "host": host, "width": width}


## Shows a `custom_dialog()` the way `prompt()` shows its own: the phone fit and sheet, otherwise `PopoutHost`.
##
## **Desktop and tablet size the window to its body here** (the Create note dialog's owner report, 2026-11-15: 380 x 100,
## the folder tree squeezed to ~50 px, the buttons over its last row). `phone_window()` turns `wrap_controls` off, so the
## window does NOT grow to its content; `popup_centered()` then uses `Window.size`, which is the engine default of 100
## high. This reads the body's laid-out minimum (`get_contents_minimum_size()`), and where the host cannot hold it
## shrinks the body's **shrinkable** children first -- any Control carrying the meta `DLG_SHRINK_FLOOR` (a height in px,
## the least it may be squeezed to; `VaultFolderPick`'s tree) -- before the window is allowed to be shorter than its
## content. The window is at most the host's visible rect less `PopoutHost.DIALOG_MARGIN` on every side and its title
## bar, so it never runs off a small host or a pop-out. Never touches the phone sheet, which fills the screen and scrolls.
static func present_custom_dialog(d: Dictionary) -> void:
	var dlg: ConfirmationDialog = d["dialog"]
	var host = d["host"]
	if bool(d["phone"]) and host.has_method("phone_fit"):
		host.phone_fit(dlg, 1.0)
	var need := Vector2i(int(d["width"]), 0)
	if not bool(d["phone"]):
		need = _fit_custom_dialog(d)
	if not phone_present(dlg, host):
		var native: bool = PopoutHost.present(dlg, host, need)
		if not bool(d["phone"]) and not native and dlg.is_embedded():
			_keep_title_clear(dlg, host)


## `popup_centered()` centres the CLIENT rect and lets the title bar (drawn above it) run to the host's top edge on a
## short host (measured 2026-11-15, 760 x 330: the title bar at y = 0). Moves an embedded dialog down just enough that
## the bar sits `PopoutHost.DIALOG_MARGIN` below the top; `_fit_custom_dialog` already left room for that and for the
## same margin at the bottom, so this never pushes the dialog off the bottom.
static func _keep_title_clear(dlg: Window, host) -> void:
	if not (host is Node) or (host as Node).get_viewport() == null:
		return
	var room_h := int((host as Node).get_viewport().get_visible_rect().size.y)
	var bar: int = dlg.get_theme_constant("title_height", "Window")
	var top: int = PopoutHost.DIALOG_MARGIN + bar
	var low := maxi(room_h - PopoutHost.DIALOG_MARGIN - dlg.size.y, top)
	dlg.position.y = clampi(dlg.position.y, top, low)


## The metadata key marking a body child that may be squeezed (its `custom_minimum_size.y` lowered, never below the
## meta's value) when the host window is too short for the whole dialog. See `present_custom_dialog`.
const DLG_SHRINK_FLOOR := "dlg_shrink_floor"


## Sizes a desktop/tablet `custom_dialog()` to its body inside its host's room and returns the size it asked for.
## Sets `min_size` and `size`, so `popup_centered()` and the pop-out fit test both read the real height.
static func _fit_custom_dialog(d: Dictionary) -> Vector2i:
	var dlg: ConfirmationDialog = d["dialog"]
	var body: Control = d["body"]
	var room := Vector2i(1 << 20, 1 << 20)
	var host = d["host"]
	if host is Node and (host as Node).get_viewport() != null:
		room = Vector2i((host as Node).get_viewport().get_visible_rect().size)
	var margin: int = PopoutHost.DIALOG_MARGIN
	## The title bar is drawn above the window's client rect and is not part of `size`.
	var bar: int = dlg.get_theme_constant("title_height", "Window")
	var avail_h := room.y - 2 * margin - bar
	var cm := dlg.get_contents_minimum_size()
	var deficit := ceili(cm.y) - avail_h
	if deficit > 0:
		for c in body.find_children("*", "Control", true, false):
			if deficit <= 0:
				break
			if not (c as Control).has_meta(DLG_SHRINK_FLOOR):
				continue
			var cur := (c as Control).custom_minimum_size.y
			var cut := minf(float(deficit), maxf(cur - float((c as Control).get_meta(DLG_SHRINK_FLOOR)), 0.0))
			(c as Control).custom_minimum_size.y = cur - cut
			deficit -= ceili(cut)
		cm = dlg.get_contents_minimum_size()
	var w := clampi(maxi(int(d["width"]), ceili(cm.x)), 1, maxi(room.x - 2 * margin, 1))
	var h := clampi(ceili(cm.y), 1, maxi(avail_h, 1))
	dlg.min_size = Vector2i(w, h)
	dlg.size = Vector2i(maxi(dlg.size.x, w), maxi(dlg.size.y, h))
	return Vector2i(w, h)


# ---------------------------------------------------------------------------
# The modal card
#
# `design/proposed-2026-09-05/Modal.dc.html`, approved by the owner 2026-09-05
# ("I like the layouts as proposed, implement those"). One pattern, three
# variants, drawn side by side in that artboard:
#
#   A CONFIRM      Cancel / Discard / Save and close -- a question with a safe
#                  answer, so the safe answer is the filled one and sits last.
#   B DESTRUCTIVE  Cancel / Clear 128 packs -- the destructive act IS the
#                  dialog's purpose, so it sits last, in a block wash, and
#                  NEVER in the accent fill.
#   C WARNINGS     Copy report / Done -- a result, not a question, so there is
#                  no Cancel.
#
# **The ordering rule, which is the whole point of the pattern and is enforced
# by `modal_choices()` rather than left to a call site:** where a safe action
# exists it is the filled one and sits last, and the destructive action beside
# it is text-only, never filled and never the rightmost. Where the destructive
# action is the only action (B) it is last -- there is nothing safe to put
# after it -- but it takes the block wash, because the accent fill is what
# tells a reader "this is the safe answer".
#
# Radius. §11's "radius 0 everywhere" is a rule from the 2026-08 desktop
# canvases; this artboard is newer and draws `border-radius:10px` on the card
# and `8px` on its insets and buttons, so the owner's 2026-08-25 ruling ("when
# two design canvases disagree, the newer one wins") settles it for a floating
# surface. Nothing that is not a modal changes: `DccTheme.outline()` still
# returns radius 0 and every existing caller of it is untouched.
#
# Colour tokens, resolved out of `dcc_theme.gd` rather than pasted from the
# artboard's hex (each was matched by grepping the hex in `dcc_theme.gd`):
#   `--pan`  #121314        -> `panel`          (the card ground)
#   `--ins`  #191c1e        -> `sunken`         (the stat block, the list)
#   `--bor`  rgba(255,.16)  -> `border`         ("anything that floats")
#   `--div`  rgba(255,.07)  -> `line_soft`      (the header rule, list rules)
#   `--faint`#6f7478        -> `text_faint`     (title, keys, the closer)
#   `--body` #c8cbcd        -> `text`           (the prose line)
#   `--sec`  #a9adb0        -> `text_secondary` (values, list text)
#   `--dim`  #8d9296        -> `text_dim`
#   `--dis`  #5f6468        -> `text_ghost`     (the foot note, and dashes)
#   `--acc`  #e0a34a        -> `accent`
#   `--accInk` #141005      -> `accent_ink`
#   `--block`#c96a5a        -> `block`
# `rgba(201,106,90,.16)` on B's button is `block` at the same alpha
# `accent_wash_2` carries for `accent`; there is no `block_wash` token, so it
# is derived from `c("block")` here rather than written as a hex.
#
# Metrics. `--pad:14px` is `role_px("bar_pad_x")` (`[14, 22]`) -- the same
# chrome inset every bar in the shell takes, and the only `ROLE` entry whose
# desktop figure is the artboard's. `--btnH:28px`, `--ctl:24px` and the card
# width have no `ROLE` counterpart at all (`btn_min_h` is `[0, 44]`, whose
# desktop `0` means "no constraint"), so they are named constants below and
# the tablet answer still comes from `btn_min_h`.
# ---------------------------------------------------------------------------

## The three modal kinds the artboard draws (confirm / destructive / warnings).
enum { MODAL_CONFIRM, MODAL_DESTRUCTIVE, MODAL_WARNINGS }

const MODAL_RADIUS := 10        ## The card. `border-radius:10px`.
const MODAL_INSET_RADIUS := 8   ## Stat block, list, buttons. `border-radius:8px`.
const MODAL_BTN_H := 28         ## `--btnH`.
const MODAL_CTL := 24           ## `--ctl`, the header's close box.
## The artboard cards are 300 px in a 300 px column; 340 is that plus the two
## 14 px pads and a little slack. It is a MINIMUM -- `wrap_controls` grows the
## card for a longer question rather than clipping it.
const MODAL_W := 340
const MODAL_STAT_H := 19        ## The stat rows' own `min-height:19px`.

## `--shadow:0 14px 34px rgba(0,0,0,.55)`. No palette token carries a shadow,
## so it is a constant here. Drawn onto the dialog's own `panel` stylebox,
## which is what `asset_library_window.gd::_build_slicer_modal()` already does
## for the one other floating card in this shell.
const MODAL_SHADOW_COLOR := Color(0, 0, 0, 0.55)
## Blur radius (34) and offset (0, 14) of `--shadow` above, in pixels.
const MODAL_SHADOW_SIZE := 34
## Offset (0, 14) px of the modal card's shadow, the second figure of the canvas `--shadow` quoted
## above; applied as `shadow_offset` in `modal_card`.
const MODAL_SHADOW_OFFSET := Vector2(0, 14)

## Meta on the list container: which dot tokens `modal_list_row()` has actually
## used. `modal_legend()` reads it, so the legend can only ever name classes
## that are really on screen -- the artboard's "wire the legend to the same
## source as the dots", made structural rather than a convention.
const MODAL_DOTS_META := "dcc_modal_dot_tokens"

## The floating card. Returns
## `{"dialog": AcceptDialog, "root": VBoxContainer, "body": VBoxContainer,
##   "title": Label, "close": Button, "variant": int}`.
##
## **One content child, deliberately.** `AcceptDialog` hands its FIRST content
## child the whole rect and lays every later sibling out on top of it; this
## shell has been bitten by that, so everything below hangs off `root`.
##
## Keyboard, and this is a capability the stock dialogs give away for free --
## losing it to a restyle would be a regression wearing conformance clothes:
##   * **Esc** cancels. `AcceptDialog` already routes `ui_cancel` to its own
##     `canceled` signal; `modal_choices()` connects that to the dismissal.
##   * **Enter** fires the last button, exactly as a stock
##     `ConfirmationDialog`'s focused OK does. Wired in `modal_choices()`
##     through `window_input`, because every button in this shell is
##     `FOCUS_NONE` and there is therefore no focused control to press.
##   * **Modality** is `AcceptDialog`'s own `exclusive`, re-asserted here after
##     the reparent so it cannot depend on a constructor default.
static func modal_card(host: Node, title: String, variant: int = MODAL_CONFIRM,
		width: int = MODAL_W) -> Dictionary:
	var dlg := AcceptDialog.new()
	dlg.title = title
	dlg.borderless = true
	dlg.wrap_controls = true
	dlg.get_ok_button().hide()
	dlg.add_theme_constant_override("buttons_min_height", 0)
	dlg.add_theme_constant_override("margin", 0)
	var card := DccTheme.outline("border", "panel")
	card.set_corner_radius_all(MODAL_RADIUS)
	card.shadow_color = MODAL_SHADOW_COLOR
	card.shadow_size = MODAL_SHADOW_SIZE
	card.shadow_offset = MODAL_SHADOW_OFFSET
	DccTheme.solid_frame(card)
	dlg.add_theme_stylebox_override("panel", card)

	var root := VBoxContainer.new()
	root.add_theme_constant_override("separation", 0)
	root.custom_minimum_size.x = width
	dlg.add_child(root)

	var pad_x := DccTheme.role_px("bar_pad_x")
	var head_pad := pad(root, pad_x, 9, pad_x, 8)
	var head := HBoxContainer.new()
	head.add_theme_constant_override("separation", 8)
	head_pad.add_child(head)
	## Tracked caps in the faint ink -- and in `block` for the destructive
	## variant, which tints its title and (via `modal_inset()`) its inset's
	## left rule, and nothing else. The header divider below stays `line_soft`
	## in all three variants, which is what the artboard draws.
	var t := DccTheme.mono_label(title.to_upper(),
		"block" if variant == MODAL_DESTRUCTIVE else "text_faint",
		DccTheme.FS_MICRO, 2)
	t.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	head.add_child(t)
	var closer := Button.new()
	closer.text = "✕"
	closer.tooltip_text = "Close"
	closer.focus_mode = Control.FOCUS_NONE
	## **`--ctl:24px` is the artboard's desktop figure, and on a phone it is 24
	## *dp* against §13's 44 dp floor** -- the same trap `_modal_btn()` already
	## handles for the action row, on the one control in this card nobody gave
	## the same treatment. Nothing else was ever going to reach it either:
	## `modal_present()` deliberately does not call `DccShell.phone_fit()`,
	## because the card's buttons are floored at construction instead, and this
	## box was not one of them. Measured at **24 dp** on a 1080 x 2400 handset
	## by `_phoneproto_probe.gd` before this line existed -- the card was the
	## only "conformant" path in the census that the probe graded `fails:tap`.
	##
	## Phone only. `_modal_btn()` has a third, tablet density
	## (`role_px("btn_min_h")`); a square icon box is not a text button and
	## that figure has not been measured here, so the tablet keeps the
	## artboard's 24 rather than inheriting an untested number.
	var closer_px := DccTheme.PHONE_TAP_MIN if DccTheme.is_phone() else MODAL_CTL
	closer.custom_minimum_size = Vector2(closer_px, closer_px)
	closer.add_theme_font_override("font", DccTheme.mono(0))
	closer.add_theme_font_size_override("font_size", DccTheme.FS_SMALL)
	closer.add_theme_color_override("font_color", DccTheme.c("text_faint"))
	closer.add_theme_color_override("font_hover_color", DccTheme.c("text_bright"))
	closer.add_theme_stylebox_override("normal", DccTheme.empty())
	closer.add_theme_stylebox_override("pressed", DccTheme.empty())
	closer.add_theme_stylebox_override("hover",
		DccTheme.flat(DccTheme.c("line_soft"), MODAL_INSET_RADIUS))
	head.add_child(closer)

	var rule := ColorRect.new()
	rule.color = DccTheme.c("line_soft")
	rule.custom_minimum_size.y = DccTheme.role_px("hairline")
	root.add_child(rule)

	var body_pad := pad(root, pad_x, 13, pad_x, 14)
	var body := VBoxContainer.new()
	body.add_theme_constant_override("separation", 11)
	body_pad.add_child(body)

	if host != null:
		stack_host(host).add_child(dlg)
	dlg.transient = true
	dlg.exclusive = true
	return {"dialog": dlg, "root": root, "body": body, "title": t,
		"close": closer, "variant": variant}

## The card's prose line -- `color:var(--body);line-height:1.5`, wrapped.
static func modal_prose(parent: Control, text: String) -> Label:
	var l := DccTheme.label(text, "text", DccTheme.FS_BODY)
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	parent.add_child(l)
	return l

## The `--ins` block the stat rows sit in. `tinted` draws the destructive
## variant's `border-left:2px solid var(--block)`.
static func modal_inset(parent: Control, tinted: bool = false) -> VBoxContainer:
	var pc := PanelContainer.new()
	var sb := StyleBoxFlat.new()
	sb.bg_color = DccTheme.c("sunken")
	sb.set_corner_radius_all(MODAL_INSET_RADIUS)
	sb.content_margin_left = 11
	sb.content_margin_right = 11
	sb.content_margin_top = 9
	sb.content_margin_bottom = 9
	if tinted:
		sb.border_color = DccTheme.c("block")
		sb.border_width_left = 2
	pc.add_theme_stylebox_override("panel", sb)
	parent.add_child(pc)
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 0)
	pc.add_child(col)
	return col

## One key/value row of a modal's stat block: an upper-cased key that expands,
## `MODAL_STAT_H` tall. Returns the row so the caller adds the value cell.
static func _modal_stat_row(parent: Control, key: String) -> HBoxContainer:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 10)
	row.custom_minimum_size.y = MODAL_STAT_H
	parent.add_child(row)
	var k := DccTheme.mono_label(key.to_upper(), "text_faint", DccTheme.FS_MICRO, 1)
	k.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(k)
	return row

## One `KEY ..... value` row inside a `modal_inset()`.
static func modal_stat(parent: Control, key: String, value: String) -> HBoxContainer:
	var row := _modal_stat_row(parent, key)
	var v := DccTheme.mono_label(value, "text_secondary", DccTheme.FS_TINY)
	v.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	row.add_child(v)
	return row

## The same row for a figure **the engine cannot supply**. Draws an em dash in
## the ghost ink and puts `why` on the row's tooltip, so the reason travels
## with the dash instead of living only in a source comment.
##
## This exists because the artboards were drawn to settle layout and their
## contents are illustrative: a plausible number in one of these slots is a
## worse outcome than a dash, and a factory makes the honest form the easy one.
static func modal_stat_absent(parent: Control, key: String, why: String) -> HBoxContainer:
	var row := _modal_stat_row(parent, key)
	var v := DccTheme.mono_label("—", "text_ghost", DccTheme.FS_TINY)
	v.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	v.mouse_filter = Control.MOUSE_FILTER_STOP
	row.add_child(v)
	row.tooltip_text = why
	v.tooltip_text = why
	return row

## The micro foot -- "the autosave is a separate slot", "source files on disk
## are not touched". A destructive confirm states what is NOT destroyed here.
static func modal_foot(parent: Control, text: String) -> Label:
	var l := DccTheme.mono_label(text, "text_ghost", DccTheme.FS_MICRO)
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	parent.add_child(l)
	return l

## Variant C's list container. Rows go in through `modal_list_row()`, which is
## also what records the dot tokens `modal_legend()` names.
static func modal_list(parent: Control) -> VBoxContainer:
	var pc := PanelContainer.new()
	var sb := StyleBoxFlat.new()
	sb.bg_color = DccTheme.c("sunken")
	sb.set_corner_radius_all(MODAL_INSET_RADIUS)
	pc.add_theme_stylebox_override("panel", sb)
	parent.add_child(pc)
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 0)
	col.set_meta(MODAL_DOTS_META, PackedStringArray())
	pc.add_child(col)
	return col

## One list row. `dot_token` empty draws the artboard's quiet "2 more" tail
## row, which carries no dot and therefore contributes nothing to the legend.
static func modal_list_row(list: VBoxContainer, dot_token: String,
		text: String) -> HBoxContainer:
	if list.get_child_count() > 0:
		var sep := ColorRect.new()
		sep.color = DccTheme.c("line_soft")
		sep.custom_minimum_size.y = DccTheme.role_px("hairline")
		list.add_child(sep)
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 0)
	list.add_child(row)
	var m := MarginContainer.new()
	m.add_theme_constant_override("margin_left", 11)
	m.add_theme_constant_override("margin_right", 11)
	m.add_theme_constant_override("margin_top", 6)
	m.add_theme_constant_override("margin_bottom", 6)
	m.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(m)
	var inner := HBoxContainer.new()
	inner.add_theme_constant_override("separation", 9)
	m.add_child(inner)
	if dot_token != "":
		inner.add_child(DccTheme.mono_label("●", dot_token, DccTheme.FS_TINY))
		var seen: PackedStringArray = list.get_meta(MODAL_DOTS_META, PackedStringArray())
		if not seen.has(dot_token):
			seen.append(dot_token)
			list.set_meta(MODAL_DOTS_META, seen)
	var l := DccTheme.mono_label(text,
		"text_secondary" if dot_token != "" else "text_ghost",
		DccTheme.FS_TINY if dot_token != "" else DccTheme.FS_MICRO)
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	inner.add_child(l)
	return row

## The legend under a `modal_list()`. `captions` maps a dot token to its
## caption; **only tokens the list actually drew are named**, read back off
## `MODAL_DOTS_META`, so a class the data never produced can never appear in
## the key. A caption with no matching dot is silently absent, which is the
## honest answer -- not a legend entry for a category that is not on screen.
static func modal_legend(parent: Control, list: VBoxContainer,
		captions: Dictionary) -> HBoxContainer:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 12)
	parent.add_child(row)
	var seen: PackedStringArray = list.get_meta(MODAL_DOTS_META, PackedStringArray())
	for token in seen:
		if not captions.has(token):
			continue
		var cell := HBoxContainer.new()
		cell.add_theme_constant_override("separation", 5)
		row.add_child(cell)
		cell.add_child(DccTheme.mono_label("●", token, DccTheme.FS_MICRO))
		cell.add_child(DccTheme.mono_label(String(captions[token]),
			"text_ghost", DccTheme.FS_MICRO))
	return row

## The action row. Right-aligned, `gap:8px`.
static func modal_actions(parent: Control) -> HBoxContainer:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	row.alignment = BoxContainer.ALIGNMENT_END
	parent.add_child(row)
	return row

## Meta key stamped on every modal button: its kind (`quiet`,
## `destructive_text` ...), so tests can tell the answers apart.
const MODAL_KIND_META := "dcc_modal_button_kind"
## The card's Enter action, stamped on the dialog by `modal_choices()`.
const MODAL_DEFAULT_META := "dcc_modal_default"

## The one button builder behind every `modal_*` answer: three density heights
## (desktop `MODAL_BTN_H`, tablet `btn_min_h`, phone `PHONE_TAP_MIN`), mono
## label, rest and hover boxes from `bg`/`hover_bg`, ink tokens `ink`/`ink_hover`.
## `kind` is only recorded in [`MODAL_KIND_META`].
static func _modal_btn(row: Control, text: String, on_press: Callable,
		kind: String, bg: Color, hover_bg: Color, ink: String,
		ink_hover: String) -> Button:
	var b := Button.new()
	b.text = text
	b.focus_mode = Control.FOCUS_NONE
	b.set_meta(MODAL_KIND_META, kind)
	## Three densities, and the phone one is not optional: these buttons are
	## ordinary content children (unlike `AcceptDialog`'s internal button bar,
	## which is why `app.gd::_floor_prompt_buttons()` had to exist), so nothing
	## else floors them and a 28 px answer on a handset is the recorded
	## "desktop pixels on a phone" bug. `is_tablet()` is deliberately false on
	## a phone -- see its own comment -- so the two cases are separate.
	var h := MODAL_BTN_H
	if DccTheme.is_tablet():
		h = DccTheme.role_px("btn_min_h")
	elif DccTheme.is_phone():
		h = DccTheme.PHONE_TAP_MIN
	b.custom_minimum_size.y = h
	b.add_theme_font_override("font", DccTheme.mono(0))
	b.add_theme_font_size_override("font_size",
		DccTheme.role_px("fs_readout") if DccTheme.is_tablet() else DccTheme.FS_TINY)
	b.add_theme_color_override("font_color", DccTheme.c(ink))
	b.add_theme_color_override("font_hover_color", DccTheme.c(ink_hover))
	b.add_theme_color_override("font_disabled_color", DccTheme.c("text_ghost"))
	var pad_x := DccTheme.role_px("btn_pad_x") if DccTheme.is_tablet() else 14
	var rest := DccTheme.flat(bg, MODAL_INSET_RADIUS)
	rest.content_margin_left = pad_x
	rest.content_margin_right = pad_x
	b.add_theme_stylebox_override("normal", rest)
	b.add_theme_stylebox_override("disabled", rest)
	var hover := DccTheme.flat(hover_bg, MODAL_INSET_RADIUS)
	hover.content_margin_left = pad_x
	hover.content_margin_right = pad_x
	b.add_theme_stylebox_override("hover", hover)
	b.add_theme_stylebox_override("pressed", hover)
	b.pressed.connect(on_press)
	row.add_child(b)
	return b

## `.btn2` -- the quiet dismissal. `background:var(--ins);color:var(--sec)`.
static func modal_quiet(row: Control, text: String, on_press: Callable) -> Button:
	return _modal_btn(row, text, on_press, "quiet", DccTheme.c("sunken"),
		DccTheme.c("raised"), "text_secondary", "text_bright")

## The destructive answer **beside a safe one** -- `.btn2`'s quiet box with the
## block ink. Text-only in the sense that matters: it never takes a fill of its
## own, never the accent, and never the rightmost slot.
static func modal_text_destructive(row: Control, text: String, on_press: Callable) -> Button:
	return _modal_btn(row, text, on_press, "destructive_text",
		DccTheme.c("sunken"), DccTheme.c("raised"), "block", "block")

## The destructive answer when it is the ONLY answer (variant B). Block wash at
## `accent_wash_2`'s alpha, block ink -- never the accent fill.
static func modal_destructive(row: Control, text: String, on_press: Callable) -> Button:
	var wash := DccTheme.c("block")
	wash.a = DccTheme.c("accent_wash_2").a
	var lit := DccTheme.c("block")
	lit.a = min(1.0, wash.a * 1.7)
	return _modal_btn(row, text, on_press, "destructive_filled", wash, lit,
		"block", "text_bright")

## `.btn` -- the safe, filled answer. `background:var(--acc);color:var(--accInk)`.
static func modal_safe(row: Control, text: String, on_press: Callable) -> Button:
	return _modal_btn(row, text, on_press, "safe", DccTheme.c("accent"),
		DccTheme.c("accent_hover"), "accent_ink", "accent_ink")

## Builds the action row for a `modal_card()` and **enforces the artboard's
## ordering**, so no call site can put the destructive answer last beside a
## safe one or draw it in the accent fill.
##
## `spec` is read with `has()` throughout -- an absent key is an absent button,
## never a button with an empty label:
##   `cancel`      String -- the quiet dismissal, always first.
##   `destructive` {"text": String, "on": Callable}
##   `safe`        {"text": String, "on": Callable}
##
## Returns `{"row", "cancel"?, "destructive"?, "safe"?, "default"?}`; the keys
## for buttons that were not asked for are omitted.
##
## Keyboard, restored rather than lost:
##   * Esc -> `canceled` -> the card closes, and the caller's `on_cancel` runs.
##   * Enter -> the LAST button, which is what a stock `ConfirmationDialog`'s
##     focused OK does. Fired from `window_input` because every button here is
##     `FOCUS_NONE`, so there is no focused control for `ui_accept` to reach.
##   * The header close box and the window's own close both take the Esc path.
static func modal_choices(card: Dictionary, spec: Dictionary) -> Dictionary:
	var dlg: AcceptDialog = card["dialog"]
	var row := modal_actions(card["body"])
	var out := {"row": row}
	var default_action := Callable()

	var has_safe: bool = spec.has("safe")
	var has_destructive: bool = spec.has("destructive")
	var on_cancel: Callable = spec["on_cancel"] if spec.has("on_cancel") else Callable()

	var dismiss := func():
		if is_instance_valid(dlg) and not dlg.is_queued_for_deletion():
			dlg.hide()
			dlg.queue_free()

	var cancel_action := func():
		var was_live: bool = is_instance_valid(dlg) and not dlg.is_queued_for_deletion()
		dismiss.call()
		if was_live and on_cancel.is_valid():
			on_cancel.call()

	if spec.has("cancel"):
		out["cancel"] = modal_quiet(row, String(spec["cancel"]), cancel_action)
		dlg.set_meta(MODAL_CANCEL_META, out["cancel"])

	if has_destructive:
		var d: Dictionary = spec["destructive"]
		var d_on: Callable = d["on"]
		var run_destructive := func():
			dismiss.call()
			d_on.call()
		if has_safe:
			## Text-only, and NOT the rightmost -- the safe answer follows it.
			out["destructive"] = modal_text_destructive(row, String(d["text"]),
				run_destructive)
		else:
			out["destructive"] = modal_destructive(row, String(d["text"]),
				run_destructive)
			default_action = run_destructive

	if has_safe:
		var s: Dictionary = spec["safe"]
		var s_on: Callable = s["on"]
		var run_safe := func():
			dismiss.call()
			s_on.call()
		out["safe"] = modal_safe(row, String(s["text"]), run_safe)
		default_action = run_safe

	if default_action.is_valid():
		out["default"] = default_action
		## Also stamped on the dialog, because a caller that puts a `LineEdit`
		## in the body needs to route `text_submitted` to the same action: a
		## focused `LineEdit` consumes Enter before `window_input` sees it, so
		## the card-level handler below cannot be the field's route too.
		dlg.set_meta(MODAL_DEFAULT_META, default_action)

	## Esc. `AcceptDialog` routes `ui_cancel` here on its own; connecting it is
	## what makes the restyle keep the capability the stock dialog had.
	dlg.canceled.connect(cancel_action)
	dlg.close_requested.connect(cancel_action)
	(card["close"] as Button).pressed.connect(cancel_action)

	## Enter.
	if default_action.is_valid():
		var fire := default_action
		dlg.window_input.connect(func(ev: InputEvent):
			if ev.is_action_pressed("ui_accept", false, true):
				dlg.set_input_as_handled()
				fire.call())
	return out

## The Cancel button of a card that has one, whatever it says ("Cancel", "Not now").
const MODAL_CANCEL_META := &"_dcc_modal_cancel"

## The button that answers `dlg` with its Cancel, or null when it has none: the card's own, the stock confirmation's, else the one
## that says "Cancel" (the shell's file browser and folder picker). Must never return any other button.
static func cancel_button(dlg: Window) -> Button:
	if dlg.has_meta(MODAL_CANCEL_META):
		return dlg.get_meta(MODAL_CANCEL_META)
	if dlg is ConfirmationDialog:
		return (dlg as ConfirmationDialog).get_cancel_button()
	for b in dlg.find_children("*", "Button", true, false):
		if (b as Button).text == "Cancel" and (b as Button).is_visible_in_tree():
			return b
	return null

## Marks a `modal_card()` dialog as a transient decision (MS-1 S4.1): `DccShell.quiescent_blockers()` makes a
## class swap wait while one is visible, by `S4_INVENTORY.md` Q-S4-3's default, as it does for every visible
## `ConfirmationDialog`. A card is an `AcceptDialog`, which a long-lived window also is, so the class alone
## cannot tell them apart; this meta does.
const TRANSIENT_CARD_META := "_dcc_transient_card"

## Opens a `modal_card()`, phone-shaped where the host is a phone. Mirrors the
## two-line `phone_present()` / `popup_centered()` pair every window in this
## shell already uses. Marks the card transient (`TRANSIENT_CARD_META`) first.
static func modal_present(card: Dictionary, host) -> void:
	var dlg: AcceptDialog = card["dialog"]
	dlg.set_meta(TRANSIENT_CARD_META, true)
	if DccTheme.is_phone():
		phone_window(dlg, host)
	if not phone_present(dlg, host):
		PopoutHost.present(dlg, host, Vector2i(int((card["root"] as Control).custom_minimum_size.x), 0))
		_fit_card_height(dlg)

## Shrinks a just-shown desktop or tablet `modal_card()` to its content and re-centres it (2026-12-08, the
## `OUTSTANDING_WORK.md` row on `app.gd::_confirm`). **Why it is needed:** `AcceptDialog` with `wrap_controls` takes its
## first size from the content's minimum at the moment it opens, when an autowrap `Label` has no width yet and so asks
## for one line per word; `popup_centered()` clamps that height to the screen, and a `Window` only ever grows to its
## minimum, so after the label wraps at the card's 340 px the window kept the tall size and the card stood from the top
## of the screen to the bottom with empty space under its buttons (frames `desktop_04`, `tablet_u1.5_04`).
## **Two frames, not one:** the first lets the layout pass wrap the text at the real width, the second lets the window
## see the label's new minimum. `reset_size()` then drops the window to that minimum, and `PopoutHost.reshape` seats it
## centred again (embedded or pop-out). Never called on the phone, whose card is a full-screen sheet by design
## (`phone_window`), and it must never change the width, which `modal_card`'s `width` fixed.
static func _fit_card_height(dlg: AcceptDialog) -> void:
	for _i in 2:
		await dlg.get_tree().process_frame
		if not is_instance_valid(dlg) or not dlg.visible:
			return
	dlg.reset_size()
	PopoutHost.reshape(dlg, dlg.size)

