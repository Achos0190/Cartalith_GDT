extends RefCounted
## IA-0 (Ruling IK, `MENU_REORGANISATION_PROPOSAL.md` section 8): the before-picture of the menus, and IA-0's bars.
## Run on the real shell, one launch per form (desktop, wide tablet, short tablet, phone):
##   python -I cartalith-native/tools/fennara_drive.py GODOT --shell <form> res://tools/ia0_menu_dump.gd --dll DLL --out DIR
## It walks the live menu bar (`menu_bar_row`'s `MenuButton`s and every submenu below them, in order) WITHOUT firing
## any `about_to_popup` (two of them do work, `CommandIndex.UNSAFE_OPEN_HANDLERS`), so each row is as the menu was built,
## and prints one "IA0|ROW|" line per row: path, id, kind (item, check, radio, submenu, readout, signpost), disabled,
## accelerator and text. Then it builds the `CommandIndex` and prints one "IA0|IDX|" line per row (group, title, kind,
## pin key, pinnable). A later milestone diffs these lines against its own run: a moved row keeps its id.
## Bars, each printed PASS or FAIL ("IA0|PASS|" / "IA0|FAIL|"):
##   - the form booted as the form asked for (`IA0_FORM`: desktop, tablet_wide, tablet_short, phone);
##   - menu rows (leaves and submenu parents, separators not counted) equal `IA0_ROWS` when it is set (the count is
##     printed either way, "IA0|COUNT|");
##   - 0 `menu:` keys carried by two or more index rows (listed as "IA0|SHAREDKEY|");
##   - 0 pinnable rows whose key `find_pin` resolves to another row;
##   - with `IA0_FIXTURE` set to a `[quick_bar]` settings file written by the shipped writer on an earlier tree, every
##     stored pin resolves to a row with its stored title, and re-storing what was read rewrites the section
##     byte-identically. With `IA0_FIXTURE_OUT` set, it instead writes such a file (24 bar and 4 dock pins spread
##     over the pinnable keys, with `quick_bar_add`, the call right-click and Customise make) for a later tree to read.
##   - no row in a list block (ids 200 000 to 211 999) is pinnable, as none was while they used id 0;
##   - with `IA0_LADDERS=1`, each list popup's handler, fired with a row's own id, sets the state that row names
##     (workspace, render quality, CPU threads, VRAM budget, fallback, undo budget, icon families). Mutant for it:
##     `_on_gpu_fallback_choice`'s `id -= ID_LIST_GPU_FALLBACK` deleted (the fallback check goes red).
## Protects: `DccMenus.ID_LIST_*` (each list popup's own id block), `CommandIndex._is_index_popup`, `find_pin`.
## Mutant: `ID_LIST_GPU_FALLBACK := ID_LIST_FIRST + 9 * ID_LIST_SPAN` -> `+ 6 *` (the Multi-GPU mode's block, the two
## popups sharing ids as every ladder did before IA-0): the shared-key bar goes red with three keys. Second mutant:
## `_is_index_popup`'s `or (id >= DccMenus.ID_LIST_FIRST and id < DccMenus.ID_LIST_END)` deleted: the list rows turn
## pinnable and the list-row bar goes red.

var _ctx
var _app
var _fails := 0


func _l(s: String) -> void:
	_ctx.log("IA0|%s" % s)


func _check(ok: bool, what: String) -> void:
	if not ok:
		_fails += 1
	_l("%s|%s" % ["PASS" if ok else "FAIL", what])


func _kind(p: PopupMenu, i: int) -> String:
	if p.get_item_submenu_node(i) != null or p.get_item_submenu(i) != "":
		return "submenu"
	var meta = p.get_item_metadata(i)
	if typeof(meta) == TYPE_STRING and String(meta) == String(DccMenus.META_READOUT):
		return "readout"
	if typeof(meta) == TYPE_STRING and String(meta) == String(DccMenus.META_SIGNPOST):
		return "signpost"
	if p.is_item_radio_checkable(i):
		return "radio"
	if p.is_item_checkable(i):
		return "check"
	return "item"


## Walks popup `p` under the path `path`, appending one dump line per row; returns the row count.
func _walk(p: PopupMenu, path: String, out: PackedStringArray) -> int:
	var n := 0
	for i in p.item_count:
		if p.is_item_separator(i):
			continue
		n += 1
		var text := p.get_item_text(i)
		var acc := p.get_item_accelerator(i)
		out.append("ROW|%s|%d|%s|%s|%s|%s" % [path, p.get_item_id(i), _kind(p, i),
			"disabled" if p.is_item_disabled(i) else "enabled", OS.get_keycode_string(acc) if acc != 0 else "-", text])
		var sub: PopupMenu = p.get_item_submenu_node(i)
		if sub == null and p.get_item_submenu(i) != "":
			sub = p.get_node_or_null(NodePath(p.get_item_submenu(i))) as PopupMenu
		if sub != null:
			n += _walk(sub, "%s ▸ %s" % [path, text], out)
	return n


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	var form := OS.get_environment("IA0_FORM")
	await ctx.wait(3.0)
	var dp: Vector2 = DccTheme.layout().get("dp", Vector2.ZERO)
	var whole := DccTheme.tablet_bar_whole(dp.x)
	_l("FORM|asked=%s phone=%s tablet=%s dp=%s whole_bar=%s" % [form, DccTheme.is_phone(), DccTheme.is_tablet(), str(dp), whole])
	var booted := ""
	if DccTheme.is_phone():
		booted = "phone"
	elif DccTheme.is_tablet():
		booted = "tablet_wide" if whole else "tablet_short"
	else:
		booted = "desktop"
	_check(booted == form, "booted as %s (asked %s)" % [booted, form])

	## The menu tree.
	var rows := PackedStringArray()
	var count := 0
	for mb in _app.menu_bar_row.get_children():
		if mb is MenuButton:
			count += _walk((mb as MenuButton).get_popup(), String((mb as MenuButton).text), rows)
	for r in rows:
		_l(r)
	_l("COUNT|menu_rows=%d" % count)
	var want := OS.get_environment("IA0_ROWS")
	if want != "":
		_check(count == int(want), "menu rows %d (want %s)" % [count, want])

	## The command index.
	var idx := CommandIndex.new()
	idx.build(_app, _app.bridge)
	var all: Array = idx.all()
	var by_key := {}
	var pinnable := 0
	var bad: PackedStringArray = []
	for r in all:
		var k := String(r.get("pin_key", ""))
		_l("IDX|%s|%s|%s|%s|%s" % [r.get("group", ""), r.get("title", ""), r.get("kind", ""), k,
			"pinnable" if bool(r.get("pinnable", false)) else "-"])
		if k.begins_with("menu:"):
			if not by_key.has(k):
				by_key[k] = []
			(by_key[k] as Array).append("%s ▸ %s" % [r.get("group", ""), r.get("title", "")])
		if bool(r.get("pinnable", false)):
			pinnable += 1
			var got := idx.find_pin(k)
			if String(got.get("title", "")) != String(r.get("title", "")) or String(got.get("group", "")) != String(r.get("group", "")):
				bad.append("%s ▸ %s [%s] -> %s ▸ %s" % [r.get("group", ""), r.get("title", ""), k, got.get("group", "-"), got.get("title", "-")])
	## The list rows stay unpinnable, as they were while they used id 0 (`CommandIndex._is_index_popup`).
	var list_pinnable: PackedStringArray = []
	for r in all:
		var rid := int(r.get("_id", -1))
		if bool(r.get("pinnable", false)) and rid >= 200000 and rid < 212000:   ## `DccMenus.ID_LIST_FIRST`..`ID_LIST_END`, as literals
			list_pinnable.append("%s ▸ %s" % [r.get("group", ""), r.get("title", "")])
	_check(list_pinnable.is_empty(), "no data-list or ladder row is pinnable (%s)" % " ;; ".join(list_pinnable))
	var shared := 0
	for k in by_key:
		if (by_key[k] as Array).size() > 1:
			shared += 1
			_l("SHAREDKEY|%s|%s" % [k, " ;; ".join(by_key[k])])
	_l("INDEX|rows=%d pinnable=%d" % [all.size(), pinnable])
	_check(all.size() > 300 and pinnable > 50, "the index is populated (rows=%d pinnable=%d)" % [all.size(), pinnable])
	_check(shared == 0, "no menu: key is carried by two rows (%d are)" % shared)
	_check(bad.is_empty(), "every pinnable key resolves to its own row (%s)" % " ;; ".join(bad))

	## Each list popup's handler, fired with a row's OWN id as a pointer fires it (`phone_menu.gd::_activate` and
	## Godot's popup both emit `id_pressed(get_item_id(i))`): the state the row names must follow. Catches a handler
	## that still reads the id as an index after IA-0 moved the ids into blocks.
	if OS.get_environment("IA0_LADDERS") == "1":
		await _ladders()

	## The [quick_bar] fixture.
	var cfg_path := DccSettings.CONFIG_PATH if OS.get_environment("CARTALITH_CONFIG_PATH") == "" else OS.get_environment("CARTALITH_CONFIG_PATH")
	var fx_out := OS.get_environment("IA0_FIXTURE_OUT")
	var fx_in := OS.get_environment("IA0_FIXTURE")
	if fx_out != "":
		var keys: Array = []
		for r in all:
			if bool(r.get("pinnable", false)) and String(r.get("pin_key", "")).begins_with("menu:"):
				keys.append([String(r["pin_key"]), String(r["title"])])
		var step := maxf(1.0, float(keys.size()) / 28.0)
		var picked := 0
		for j in 28:
			var e: Array = keys[mini(int(j * step), keys.size() - 1)]
			var why := DccSettings.quick_bar_add("bar" if picked < 24 else "dock", e[0], e[1])
			if why == "":
				picked += 1
		_check(picked == 28, "fixture: 28 pins stored by the shipped writer (%d)" % picked)
		_check(DirAccess.copy_absolute(cfg_path, fx_out) == OK, "fixture written to %s" % fx_out)
	elif fx_in != "":
		var fx := ConfigFile.new()
		_check(fx.load(fx_in) == OK, "fixture %s loads" % fx_in)
		var live := ConfigFile.new()
		live.load(cfg_path)
		for k in fx.get_section_keys("quick_bar"):
			live.set_value("quick_bar", k, fx.get_value("quick_bar", k))
		live.save(cfg_path)
		DccSettings._loaded = false
		DccSettings._cfg = null
		var n_pins := 0
		var wrong: PackedStringArray = []
		for list in ["bar", "dock"]:
			for e in DccSettings.quick_bar_value(list):
				n_pins += 1
				var got := idx.find_pin(String(e["k"]))
				if String(got.get("title", "")) != String(e["t"]):
					wrong.append("%s %s '%s' -> '%s'" % [list, e["k"], e["t"], got.get("title", "-")])
		_l("FIXTURE|pins=%d" % n_pins)
		_check(n_pins == 28, "fixture: 28 pins read back (%d)" % n_pins)
		_check(wrong.is_empty(), "fixture: every stored pin resolves to its stored title (%s)" % " ;; ".join(wrong))
		var before := _section(cfg_path)
		DccSettings.set_quick_bar_value("bar", DccSettings.quick_bar_value("bar"))
		DccSettings.set_quick_bar_value("dock", DccSettings.quick_bar_value("dock"))
		_check(before != "" and _section(cfg_path) == before and before == _section(fx_in),
			"fixture: re-storing what was read rewrites [quick_bar] byte-identically")
	_l("DONE fails=%d" % _fails)


func _fire(p: PopupMenu, i: int) -> void:
	p.id_pressed.emit(p.get_item_id(i))
	await _ctx.wait(0.3)


func _ladders() -> void:
	var m = _app.menus
	var b = _app.bridge
	await _fire(m._workspace_popup, 1)
	_check(String(_app.active_domain()) == String(DccShell.DOMAINS[1].id), "Window ▸ Workspace row 1 selects %s (%s)" % [DccShell.DOMAINS[1].id, _app.active_domain()])
	await _fire(m._workspace_popup, 0)
	_check(String(_app.active_domain()) == String(DccShell.DOMAINS[0].id), "and row 0 selects %s back" % DccShell.DOMAINS[0].id)
	var tiers: Array = b.quality_tiers()
	var was := String(b.quality_tier())
	var k := (tiers.find(was) + 1) % tiers.size()
	await _fire(m._quality_popup, k)
	_check(String(b.quality_tier()) == String(tiers[k]), "Render quality row %d sets %s (%s)" % [k, tiers[k], b.quality_tier()])
	await _fire(m._quality_popup, tiers.find(was))
	await _fire(m._cpu_threads_popup, 1)
	_check(DccSettings.cpu_thread_count() == int(m._cpu_thread_choices[1]), "CPU worker threads row 1 stores %d (%d)" % [m._cpu_thread_choices[1], DccSettings.cpu_thread_count()])
	await _fire(m._cpu_threads_popup, 0)
	await _fire(m._gpu_vram_popup, 1)
	_check(is_equal_approx(float(b.gpu_vram_budget_gb()), float(m.GPU_VRAM_CHOICES[1])), "VRAM budget row 1 sets %s GB (%s)" % [m.GPU_VRAM_CHOICES[1], b.gpu_vram_budget_gb()])
	await _fire(m._gpu_vram_popup, 0)
	await _fire(m._gpu_fallback_popup, 2)
	_check(String(b.gpu_vram_fallback()) == "fail_with_error", "Fallback row 2 sets fail_with_error (%s)" % b.gpu_vram_fallback())
	await _fire(m._gpu_fallback_popup, 0)
	_check(String(b.gpu_vram_fallback()) == "cpu_tile_pass", "and row 0 sets cpu_tile_pass back")
	await _fire(m._undo_budget_popup, 2)
	m._refresh_undo_budget_menu()
	_check(m._undo_budget_popup.is_item_checked(2), "Undo history row 2 is the ticked budget after it is chosen")
	await _fire(m._undo_budget_popup, 1)
	await _fire(m._icon_families_popup, 0)
	await _ctx.wait(0.6)
	var alw = _app.get("asset_library_window")
	_check(alw != null and (alw as Window).visible, "Icon families row 0 opens the Asset library")
	if alw != null:
		(alw as Window).hide()


## The `[quick_bar]` section's text in the file at `path`, up to the next section, or "".
func _section(path: String) -> String:
	var f := FileAccess.open(path, FileAccess.READ)
	if f == null:
		return ""
	var t := f.get_as_text()
	var at := t.find("[quick_bar]")
	if at < 0:
		return ""
	var nxt := t.find("\n[", at + 1)
	return t.substr(at, (nxt - at) if nxt >= 0 else -1)
