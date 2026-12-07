extends RefCounted
## Preferences ▸ Text size (owner request 2026-12-07, `OUTSTANDING_WORK.md`): scales the interface's FONT sizes only,
## separately from the UI scale (`DccSettings.UI_SCALES`, which scales every dimension). The factor is stored per user
## (`DccSettings.text_size()`), never in a world.
##
## **Why a walker and not a theme.** The shell has no `Theme` resource: every size is an explicit
## `add_theme_font_size_override` at a call site (about 190 of them, plus the `DccTheme.label` family and the phone
## `_pfont`), and a plain control with none reads Godot's default. Godot has no global font-scale knob, and editing the
## call sites would touch hundreds of lines, so this file rewrites the override on each node instead, in one place.
##
## **Contract.**
##  - At a factor of exactly 1.0 it is the identity by control flow: nothing is walked, nothing is written, and any
##    override it made earlier is put back (`restore`), so a default install is the pre-feature shell (never "scaled by
##    1.0 and rounded").
##  - It multiplies the size a node ALREADY has, so every earlier pass (`phone_fit`, `_pfont`, `tablet_fit`, the tablet's
##    content scale) is kept and the text factor rides on top of them.
##  - Per node and key it remembers `[base, applied, was_override]` in meta `META`. If the node's current size is not the
##    `applied` it wrote, somebody re-set it since, and the current size is the new base; the walk never compounds
##    (150 % twice is 150 %, not 225 %).
##  - It never touches a size it cannot read as positive (a node type without that theme item answers 0), and never
##    writes below 1.
##  - It changes no `custom_minimum_size`, rect or position: bigger text makes a control's content minimum bigger and
##    the containers grow it, which is the "controls grow to fit" requirement; anything that does not is a layout bug
##    for `tools/menu_visual_drive.gd` (TRUNC) to find.

## The factor currently in force, published by `DccShell.apply_text_size()` for code that RE-SETS a font size after the
## walk (`DccWidgets.style_popup` runs on every popup open and writes the base size back): such code calls `apply(node,
## factor)` after its own writes. 1.0 until the shell says otherwise.
static var factor := 1.0

## A label that sizes its own minimum width from its text and the room left (`DccShell._fit_status_tail`'s status hint) sets
## this meta so `_scale_label_column` leaves it alone: scaling a width the shell recomputes is a fight, not a growth.
const NO_COLUMN_META := "dcc_text_size_no_column"

## Meta key under which a node keeps `{font key: [base, applied, was_override]}`.
const META := "dcc_text_size"

## The five per-style sizes a `RichTextLabel` carries (`font_size` alone does nothing there).
const _RICH_KEYS: PackedStringArray = ["normal_font_size", "bold_font_size", "italic_font_size",
	"bold_italic_font_size", "mono_font_size"]


## The font-size theme items `n` draws text with; empty when `n` draws none (a container, a panel). A `PopupMenu` is a
## `Window`, not a `Control`, so both are handled. A `Window`'s own item is its title.
static func keys_for(n: Node) -> PackedStringArray:
	if n is RichTextLabel:
		return _RICH_KEYS
	if n is PopupMenu:
		return PackedStringArray(["font_size", "font_separator_size"])
	if n is Window:
		return PackedStringArray(["title_font_size"])
	if n is Tree:
		return PackedStringArray(["font_size", "title_button_font_size"])
	if n is Label or n is BaseButton or n is LineEdit or n is TextEdit or n is ItemList or n is TabBar \
			or n is TabContainer or n is MenuBar or n is ProgressBar:
		return PackedStringArray(["font_size"])
	return PackedStringArray()


## Scales `n`'s font sizes to `k` times what they were before this file touched them (`restore`s at 1.0).
static func apply(n: Node, k: float) -> void:
	var keys := keys_for(n)
	if keys.is_empty():
		return
	var rec: Dictionary = n.get_meta(META, {})
	for key in keys:
		var has_ov: bool = n.has_theme_font_size_override(key)
		var cur: int = n.get_theme_font_size(key)
		if cur <= 0:
			continue
		var base := cur
		var was_ov := has_ov
		var prev: Variant = rec.get(key)
		if prev != null and has_ov and cur == int(prev[1]):
			base = int(prev[0])
			was_ov = bool(prev[2])
		if is_equal_approx(k, 1.0):
			if prev != null and has_ov and cur == int(prev[1]):
				if was_ov:
					n.add_theme_font_size_override(key, base)
				else:
					n.remove_theme_font_size_override(key)
			rec.erase(key)
			continue
		var target := maxi(1, int(round(float(base) * k)))
		if target != cur or not has_ov:
			n.add_theme_font_size_override(key, target)
		rec[key] = [base, target, was_ov]
	_scale_label_column(n, k, rec)
	if rec.is_empty():
		if n.has_meta(META):
			n.remove_meta(META)
	else:
		n.set_meta(META, rec)


## A `Label` whose width is FIXED by `custom_minimum_size.x` and that ellipsises or clips (a dock row's label column,
## `right_dock.gd::_FIELD_LABEL_W`, `DccWidgets.ROW_LABEL_W`) holds a number of characters, not of pixels: at 150 % "Boundary +
## distance" needed 158 px in a 116 px column (measured 2026-12-07, `menu_visual_drive.gd` TRUNC). Its minimum width grows with
## the text, so the column and, through the row's content minimum, the dock grow with it. Never shrinks a column (a factor under
## 1.0 leaves it as it was). Recorded under the key `_min_x` as `[base, applied]`, read back like a font size.
static func _scale_label_column(n: Node, k: float, rec: Dictionary) -> void:
	if not (n is Label):
		return
	var l := n as Label
	if l.has_meta(NO_COLUMN_META):
		return
	if not (l.clip_text or l.text_overrun_behavior != TextServer.OVERRUN_NO_TRIMMING):
		return
	var cur := l.custom_minimum_size.x
	var prev: Variant = rec.get("_min_x")
	var base := cur
	if prev != null and is_equal_approx(cur, float(prev[1])):
		base = float(prev[0])
	if base <= 0.0:
		return
	var target := roundf(base * maxf(k, 1.0))
	if is_equal_approx(target, base):
		if prev != null and is_equal_approx(cur, float(prev[1])):
			l.custom_minimum_size.x = base
		rec.erase("_min_x")
		return
	l.custom_minimum_size.x = target
	rec["_min_x"] = [base, target]


## Applies `k` to `root` and everything under it, internal children included (an `OptionButton`'s popup, a `SpinBox`'s
## line edit). Walk the scene tree's root to reach every embedded dialog and popup window.
static func apply_tree(root: Node, k: float) -> void:
	apply(root, k)
	for ch in root.get_children(true):
		apply_tree(ch, k)


## The size `n` has before this file scaled it (what a legibility FLOOR must be compared against: `DccShell._tablet_fit_walk`
## raises a label under the tablet role's minimum, and read after the walk it would see 14 for a 9 px label scaled to
## 150 % and never raise it to the floor, leaving the text smaller than 100 % scaled). The current size when never scaled.
static func base_size(n: Node, key: String = "font_size") -> int:
	var rec: Dictionary = n.get_meta(META, {})
	var cur: int = n.get_theme_font_size(key)
	if rec.has(key) and n.has_theme_font_size_override(key) and cur == int(rec[key][1]):
		return int(rec[key][0])
	return cur
