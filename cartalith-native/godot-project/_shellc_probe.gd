extends SceneTree
## Refactor R1.5 block C, the shell items: one leg per item, HEADLESS (nothing here reads a pixel; the pixel legs are the
## windowed runs named in `docs/evidence/refactor-r1.5-shell-c-2026-12-22/README.md`).
##
##   godot --headless --path <project copy> --script res://_shellc_probe.gd            (exit 0 held, 1 a check failed)
##
## Each leg has a named literal mutant in that folder's `tools/shellc_mutants.py`, which must turn this probe red.

var _fails := 0
var _checks := 0

func _check(ok: bool, what: String) -> void:
	_checks += 1
	if not ok:
		_fails += 1
	print(("OK   " if ok else "FAIL ") + what)


func _init() -> void:
	_leg_fx03()
	_leg_fx13()
	_leg_s03()
	_leg_s04()
	_leg_s05()
	print("SHELLC RESULT: %s checks=%d fails=%d" % ["PASS" if _fails == 0 else "FAIL", _checks, _fails])
	quit(0 if _fails == 0 else 1)


# -- FX-03: equal populations keep one order ----------------------------------

## The population lists and how many of their sorts go through `DccWidgets.largest_first`. Counted at the sites on
## 2026-12-22; a list that goes back to its own comparator lowers its count.
const LARGEST_FIRST_SITES := {
	"res://shell/faction_roster_window.gd": 3,
	"res://shell/right_dock.gd": 2,
	"res://shell/workspaces/civilization_workspace.gd": 3,
	"res://shell/world_data_window.gd": 1,
}

## Answers `VaultWindow._pwn_compute`'s three reads with 60 places that differ only in their row.
class StubBridge extends EngineBridge:
	func vault_all_links() -> Array:
		return []
	func get_factions() -> Array:
		return []
	func settlements() -> Array:
		var out: Array = []
		for i in 60:
			out.append({"tid": 1000 - i, "name": "Alike", "kind": "town", "population": 700, "faction": 0, "x": 1, "y": 1})
		return out


## Protects: rows of equal population keep the engine's row order, whatever else is in the list. 60 rows, because
## Godot's sort is an insertion sort (stable) up to 16 elements and only shuffles ties above that.
func _leg_fx03() -> void:
	var rows: Array = []
	for i in 60:
		rows.append({"index": i, "tid": 900 - i, "faction": 1, "pop": [500, 80, 500, 1200][i % 4]})
	var want: Array = []
	for p in [1200, 500, 80]:
		for r in rows:
			if r["pop"] == p:
				want.append(r["index"])
	var got: Array = DccWidgets.largest_first(rows, func(r): return r["pop"]).map(func(r): return r["index"])
	_check(got == want, "FX-03 60 rows, three populations: largest first, ties in row order")
	_check(rows[0]["index"] == 0 and rows[59]["index"] == 59, "FX-03 the caller's own array is left as it was")
	## The composite key: garrison, then population, then the row; no garrison figure last, and never read as 0.
	var g: Array = []
	for i in 60:
		var r := {"index": i, "faction": 1, "pop": 100 + (i % 2)}
		if i % 3 != 0:
			r["garrison"] = 0 if i % 3 == 1 else 7
		g.append(r)
	var want_g: Array = []
	for k in [[2, 101], [2, 100], [1, 101], [1, 100], [0, 101], [0, 100]]:
		for i in 60:
			if i % 3 == k[0] and 100 + (i % 2) == k[1]:
				want_g.append(i)
	_check(FactionRosterWindow._garrison_places(g, 1).map(func(r): return r["index"]) == want_g,
		"FX-03 garrison places: garrison, then population, then row order; no figure sorts last")
	## The vault's own three-key list (class, population, name): places alike in all three keep the row order.
	var vw := VaultWindow.new()
	vw.bridge = StubBridge.new()
	var ids: Array = (vw._pwn_compute("settlement")["rows"] as Array).map(func(r): return r["index"])
	_check(ids == range(60), "FX-03 places without notes: 60 alike places in row order")
	vw.bridge.free()
	vw.free()
	for f in LARGEST_FIRST_SITES:
		var n: int = FileAccess.get_file_as_string(f).count("DccWidgets.largest_first(")
		_check(n == LARGEST_FIRST_SITES[f], "FX-03 %s sorts %d population lists through largest_first (%d)" % [f, LARGEST_FIRST_SITES[f], n])


# -- FX-13 with S-02: one thousands separator, one helper ------------------------

## Every `.gd` file under `dir`, recursively.
func _scripts(dir: String) -> Array[String]:
	var out: Array[String] = []
	for f in DirAccess.get_files_at(dir):
		if f.ends_with(".gd"):
			out.append(dir.path_join(f))
	for d in DirAccess.get_directories_at(dir):
		out.append_array(_scripts(dir.path_join(d)))
	return out


## Protects: the grouped text itself, literal by literal (a `|` stands for U+202F here), the negative with a multiple of
## three digits that the old export form wrote as `- 123 456`, the texts that must stay plain, and that no second
## grouping loop comes back.
func _leg_fx13() -> void:
	var sep := char(0x202F)
	for c in [["0", "0"], ["999", "999"], ["1000", "1|000"], ["1234567", "1|234|567"], ["-999", "-999"], ["-1000", "-1|000"],
			["-123456", "-123|456"], ["12345.6", "12|345.6"], ["-123456.789", "-123|456.789"], ["100.25", "100.25"]]:
		var got := DccUnits.group_digits(c[0])
		_check(got == String(c[1]).replace("|", sep), "FX-13 group_digits(%s) = %s" % [c[0], got.replace(sep, "|")])
	_check(DccUnits.thousands(-1234567) == "-1%s234%s567" % [sep, sep], "FX-13 thousands(-1234567)")
	_check(FactionRosterWindow._thousands(20655) == "20%s655" % sep, "FX-13 the roster's name for it gives the same text")
	_check(DccUnits.format_thousands(4812.0) == "4%s812 km" % sep and DccUnits.format_area(3500.4) == "3%s500 km²" % sep,
		"FX-13 distances and areas use it")
	## Kept plain: a name the project saves, and both sides of a search.
	var rd: GDScript = load("res://shell/right_dock.gd")
	_check(rd.plan_route_name("Distance", 1933.0) == "From Distance measure (1 933 km straight)", "FX-13 a measured route's saved name holds an ordinary space")
	_check(FileAccess.get_file_as_string("res://shell/journey_planner_view.gd").contains('"Journey %d — %s" % [_journeys.size() + 1, DccUnits.plain('),
		"FX-13 the suggested journey name goes through plain()")
	var ps: RefCounted = load("res://shell/place_search.gd").new()
	ps._rows = [{"name": "Kessra", "kind": "town", "subtitle": "Town · pop 20%s655 · none" % sep}]
	_check(ps.search("20 655").size() == 1 and ps.search("20%s655" % sep).size() == 1 and ps.search("20655").is_empty(),
		"FX-13 place search finds a population typed with an ordinary space, or pasted")
	var ci: RefCounted = load("res://shell/command_index.gd").new()
	ci._rows = [{"title": "LOD 0–5   1%s365 tiles" % sep, "group": "Preferences", "blurb": ""}]
	_check(ci.search("1 365").size() == 1, "FX-13 command search finds a tile count typed with an ordinary space")
	## One implementation: the escape and the three loop shapes the old copies had occur in no other shell file.
	var hits: Array = []
	var files := _scripts("res://shell")
	files.append("res://map_overlay.gd")
	var loops := RegEx.create_from_string("% 3 == 0 and i > 0|\\(\\w+\\.length\\(\\) - i\\) % 3 == 0|substr\\(\\w+\\.length\\(\\) - 3\\) \\+ ")
	for f in files:
		var src := FileAccess.get_file_as_string(f)
		if loops.search(src) != null or (f != "res://shell/dcc_units.gd" and src.contains('"\\u202f"')):
			hits.append(f)
	_check(files.size() > 100 and hits.is_empty(), "FX-13 no other grouping loop in %d shell scripts %s" % [files.size(), hits])
	_check(loops.search("if i > 0 and (s.length() - i) % 3 == 0:") != null and loops.search('out = " " + s.substr(s.length() - 3) + out') != null
		and loops.search("if c % 3 == 0 and i > 0:") != null, "FX-13 control: the scan sees all three old loop shapes")


# -- S-03: one menu walk ---------------------------------------------------------

## Protects: the walk visits every item, goes into every submenu (a blank-titled one included, which the command index
## used to lose), and lets a visitor stop a descent; and each surface's own row filter over the same menu. The real menus'
## lists are dumped before and after by `_shellc_dump_probe.tscn`.
func _leg_s03() -> void:
	var root := PopupMenu.new()
	root.add_item("Alpha", 101)
	root.add_separator("BAND")
	var sub := PopupMenu.new()
	sub.name = "Blank"
	sub.add_item("Hidden command", 102)
	sub.set_item_accelerator(0, KEY_MASK_CTRL | KEY_H)
	root.add_child(sub)
	root.add_submenu_item("", "Blank", 103)
	var packs := PopupMenu.new()
	packs.name = "Packs"
	packs.add_item("Export", 104)
	root.add_child(packs)
	root.add_submenu_item("Art packs", "Packs", 105)
	root.set_item_accelerator(3, KEY_MASK_CTRL | KEY_P)
	var seen: Array = []
	var entered: Array = []
	DccWidgets.walk_menu(root, func(p: PopupMenu, i: int) -> void: seen.append(p.get_item_id(i)), func(p: PopupMenu) -> void: entered.append(p))
	_check(seen == [101, -1, 103, 102, 105, 104], "S-03 every item once, in menu order, submenus where they hang %s" % [seen])
	_check(entered == [root, sub, packs], "S-03 `enter` runs once per popup, before its items")
	seen.clear()
	DccWidgets.walk_menu(root, func(p: PopupMenu, i: int) -> bool:
		seen.append(p.get_item_id(i))
		return p.get_item_id(i) == 105)
	_check(seen.has(102) and seen.has(105) and not seen.has(104), "S-03 a visitor that returns true stops that descent and no other")
	var ci: RefCounted = load("res://shell/command_index.gd").new()
	ci._walk_popup(root, "Test")
	_check(ci._rows.map(func(r): return r["title"]) == ["Alpha", "Hidden command", "Export"],
		"S-03 the command index lists leaves only, a blank-titled submenu's included %s" % [ci._rows.map(func(r): return r["title"])])
	var out: Array = []
	var sd := ShortcutsDialog.new()
	DccWidgets.walk_menu(root, sd._list_item.bind("Test", out))
	_check(out.map(func(r): return r[3]) == [102, 105], "S-03 the shortcuts list keeps a submenu row that has an accelerator %s" % [out.map(func(r): return r[3])])
	sd.free()
	root.free()


# -- S-04: the dock thumbnail fits the City Viewer's box --------------------------

## Protects: one box for both pictures, water included, literal by literal. The before/after crops of real towns are
## `_shellc_dump_probe.tscn`'s `thumb_*` frames.
func _leg_s04() -> void:
	var town := {"buildings": [PackedVector2Array([Vector2(100, 100), Vector2(200, 100), Vector2(200, 200)])],
		"river": PackedVector2Array([Vector2(230, 0), Vector2(230, 300)]), "river_w": 10.0}
	var box := CityViewerWindow.fit_box(town)
	## Built 100..200 square; the river 30 m east pulls the box to x = 240 (one river width past it); then 8 % each side.
	_check(box.is_equal_approx(Rect2(88.8, 92.0, 162.4, 116.0)), "S-04 a river 30 m outside the built mass is inside the box %s" % box)
	town.erase("river")
	_check(CityViewerWindow.fit_box(town).is_equal_approx(Rect2(92, 92, 116, 116)), "S-04 the same town without a river fits its built mass")
	var cv := CityViewerWindow.new()
	cv._layout = {"wall_ring": PackedVector2Array([Vector2(0, 0), Vector2(50, 0), Vector2(50, 50)])}
	_check(cv._fit_box() == CityViewerWindow.fit_box(cv._layout) and cv._fit_box().is_equal_approx(Rect2(-4, -4, 58, 58)), "S-04 the viewer's own frame is that function")
	cv.free()
	var dock := FileAccess.get_file_as_string("res://shell/right_dock.gd")
	_check(dock.count("CityViewerWindow.fit_box(layout)") == 1 and not dock.contains("func _plan_fit_box"), "S-04 the dock calls it and keeps no copy")


# -- S-05: one sRGB threshold ------------------------------------------------------

## The f32 whose bits are `u`; a `Color` channel is an f32.
func _f32(u: int) -> float:
	var b := PackedByteArray([0, 0, 0, 0])
	b.encode_u32(0, u)
	return b.decode_float(0)


## Protects: the overlay's and the highlighter's linear light are the sRGB standard's (IEC 61966-2-1), threshold 0.04045,
## checked in the band between it and the 0.03928 both scripts used before (0.04 lies in it, where the two arms differ by
## about 5e-7), and that no 8-bit channel value moved against that old form.
func _leg_s05() -> void:
	var ov: GDScript = load("res://map_overlay.gd")
	var hi: GDScript = load("res://shell/markdown_highlighter.gd")
	var old := func(v: float) -> float: return v / 12.92 if v <= 0.03928 else pow((v + 0.055) / 1.055, 2.4)
	_check(ov._lin(0.04) == 0.04 / 12.92 and ov._lin(0.04) != old.call(0.04), "S-05 0.04 is on the straight part")
	_check(ov._lin(0.0405) == pow(0.0955 / 1.055, 2.4) or is_equal_approx(ov._lin(0.0405), pow(0.0955 / 1.055, 2.4)), "S-05 0.0405 is on the power part")
	var c := Color(_f32(0x3d23d70a), 0.5, 0.25)   ## 0x3d23d70a = 0.04 as an f32
	_check(hi._luminance(c) == ov.rel_luminance(c), "S-05 the highlighter and the overlay agree inside the band")
	var moved := 0
	for v in 256:
		moved += int(ov._lin(Color8(v, v, v).r) != old.call(Color8(v, v, v).r))
	_check(moved == 0, "S-05 no 8-bit channel value moved (%d)" % moved)
	var files := _scripts("res://shell")
	files.append("res://map_overlay.gd")
	var n := {}
	for f in files:
		var src := FileAccess.get_file_as_string(f)
		for t in ["<= 0.03928", "<= 0.04045"]:
			if src.contains(t):
				n[f] = src.count(t)
	_check(n == {"res://shell/overlay_adjust.gd": 1}, "S-05 one script holds the threshold %s" % n)
	_leg_s05_glyphs(ov, old)


## All 16 777 216 8-bit pin fills. Each choice is `contrast(white, fill) >= contrast(PIN_GLYPH_DARK, fill)`, so with
## Y the fill's luminance only the dark ink's own luminance depends on the threshold: 1.05 / (Y + 0.05) against
## (max(Y, D) + 0.05) / (min(Y, D) + 0.05). Counted for the shipped D and the old D; the review measured 34 changes.
func _leg_s05_glyphs(ov: GDScript, old: Callable) -> void:
	var dark: Color = ov.PIN_GLYPH_DARK
	var d_new: float = ov.rel_luminance(dark)
	var d_old: float = 0.2126 * old.call(dark.r) + 0.7152 * old.call(dark.g) + 0.0722 * old.call(dark.b)
	var lin := PackedFloat64Array()
	for v in 256:
		lin.append(ov._lin(Color8(v, 0, 0).r))
	## White on both sides loses only where (Y + 0.05)^2 > 1.05 * (D + 0.05); the flips lie between the two thresholds.
	var t_new := sqrt(1.05 * (d_new + 0.05)) - 0.05
	var t_old := sqrt(1.05 * (d_old + 0.05)) - 0.05
	var lo := minf(t_new, t_old) - 1e-9
	var up := maxf(t_new, t_old) + 1e-9
	var flips := 0
	var near := 0
	var to_white := 0
	for r in 256:
		for g in 256:
			var rg := 0.2126 * lin[r] + 0.7152 * lin[g]
			if rg > up or rg + 0.0722 < lo:
				continue
			for b in 256:
				var y := rg + 0.0722 * lin[b]
				if y < lo or y > up:
					continue
				near += 1
				var fill := Color8(r, g, b)
				var was: bool = 1.05 / (y + 0.05) >= (maxf(y, d_old) + 0.05) / (minf(y, d_old) + 0.05)
				var now: bool = ov.contrast_ratio(Color.WHITE, fill) >= ov.contrast_ratio(dark, fill)
				flips += int(was != now)
				to_white += int(now and not was)
	_check(flips == 34, "S-05 pin fills whose glyph ink changes: %d of 16777216 (%d to white; %d fills within reach)" % [flips, to_white, near])
