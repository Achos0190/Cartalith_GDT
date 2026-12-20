extends "res://tools/world_timeline_drive.gd"
## Owner request 2026-12-20: "my vault has several chronos timeline blocks; make sure this scan and import works on all
## devices (check first)". A CHECK, not a fix: through the REAL shell on each form it connects a scratch COPY of the owner's
## vault (`REAL`, never the owner's folder), scans it, compares what the scan found with an independent count made here
## (a RegEx over the note text, not `chronos::parse`), then imports the chronos note onto a new world by real clicks and
## reads the strip (count line, the canvas's bands and events). A second part scans a synthetic folder (`EDGE`) of
## deliberately odd fences and reports what the scan does with each; those lines are information, not checks, because
## whether Obsidian's own Chronos plugin draws them is not decided here.
## Run: python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|tablet|phone res://tools/chronos_vault_check_drive.gd
##   --dll DLL --out DIR --root C:/cw/cvc_scratch
## Private text rule: this drive logs a note's path, a block's counts and years; never a title or a description.

const REAL := "C:/cw/chronos_scratch/vault"
## `CVC_VAULT` swaps the vault folder, for the positive control (a copy with one block line made unreadable must turn the
## item-count check red).
var _real := OS.get_environment("CVC_VAULT") if OS.get_environment("CVC_VAULT") != "" else REAL
const EDGE := "C:/cw/chronos_scratch/edge"

var _fence_re := RegEx.new()
var _item_re := RegEx.new()


## `{rel: {blocks, items, ...}}` for every `.md` under `root`, counted with a RegEx and no use of the Rust parser. A fence
## is a line that is only backticks (3 or more, any indent) plus `chronos`; it closes on a line of only backticks at least
## as long; an unclosed one runs to the end (CommonMark). Items are lines that start `-`, `@`, `*` or `=` then `[`.
func _expected(root: String) -> Dictionary:
	_fence_re.compile("^\\s*(`{3,})\\s*chronos\\s*$")
	_item_re.compile("^\\s*[-@*=]\\s*\\[")
	var out := {}
	var stack := [""]
	while not stack.is_empty():
		var rel: String = stack.pop_back()
		var d := DirAccess.open(root.path_join(rel))
		if d == null:
			continue
		for s in d.get_directories():
			stack.append(rel.path_join(s) if rel != "" else s)
		for f in d.get_files():
			if not f.to_lower().ends_with(".md"):
				continue
			var r: String = rel.path_join(f) if rel != "" else f
			var lines := FileAccess.get_file_as_string(root.path_join(r)).replace("\r", "").split("\n")
			var blocks := 0
			var items := 0
			var open := 0
			for l in lines:
				if open == 0:
					var m := _fence_re.search(l)
					if m != null:
						open = m.get_string(1).length()
						blocks += 1
				else:
					var t: String = l.strip_edges()
					if t.length() >= open and t.replace("`", "") == "":
						open = 0
					elif _item_re.search(l) != null:
						items += 1
			if blocks > 0:
				out[r] = {"blocks": blocks, "items": items}
	return out


## Every scan page of the connected vault, like the strip's own paging (`SCAN_PAGE` reads a page).
func _scan_all() -> Dictionary:
	var cands: Array = []
	var next := 0
	var scanned := 0
	var pages := 0
	while next >= 0 and pages < 200:
		var got: Dictionary = bridge.world_gen.timelines_scan(next, 50)
		if not bool(got.get("ok", false)):
			return {"ok": false, "error": String(got.get("error", ""))}
		cands.append_array(got.get("candidates", []))
		scanned += int(got.get("scanned", 0))
		next = int(got.get("next", -1))
		pages += 1
	return {"ok": true, "candidates": cands, "scanned": scanned, "pages": pages}


func _edge_files() -> Dictionary:
	var f := {}
	f["crlf.md"] = "# a\r\n\r\n```chronos\r\n- [1200] A\r\n@ [1100~1300] B\r\n* [1250] C\r\n```\r\n"
	f["indent3.md"] = "text\n\n   ```chronos\n   - [1200] A\n   ```\n"
	f["indent4.md"] = "text\n\n    ```chronos\n    - [1200] A\n    ```\n"
	f["listitem.md"] = "- item\n  ```chronos\n  - [1200] A\n  - [1300] B\n  ```\n"
	f["callout.md"] = "> [!note]\n> ```chronos\n> - [1200] A\n> ```\n"
	f["unclosed.md"] = "text\n```chronos\n- [1200] A\n- [1300] B\n"
	f["tilde.md"] = "~~~chronos\n- [1200] A\n~~~\n"
	f["frontmatter.md"] = "---\ntitle: x\ntags: [a]\n---\n\n```chronos\n- [1200] A\n```\n"
	f["two_blocks.md"] = "```chronos\n- [1200] A\n```\n\ntext\n\n```chronos\n- [1300] B\n= [1400] C\n```\n"
	f["upper.md"] = "```Chronos\n- [1200] A\n```\n"
	f["four_ticks.md"] = "````chronos\n- [1200] A\n```\n- [1300] B\n````\n"
	f["trailing_space.md"] = "```chronos   \n- [1200] A\n```\n"
	f["space_before_lang.md"] = "``` chronos\n- [1200] A\n```\n"
	f["info_string.md"] = "```chronos title=x\n- [1200] A\n```\n"
	f["odd_lines.md"] = "```chronos\n- [ 1200 ] spaced year\n- [1200 ~ 1300] spaced range\n- [1200~] open end\n- [1200-05-03T10:00:00~1300] time\n- [1200]no space name\n+ [1200] wrong symbol\n- [4349-09] year-month\n- [-300~250] negative\n- [1200] #red {g} name | desc\n```\n"
	f["empty_block.md"] = "```chronos\n```\n"
	f["bom.md"] = "\ufeff```chronos\n- [1200] A\n```\n"
	var big := "```chronos\n"
	for i in 3000:
		big += "- [%d] item %d | d\n" % [1000 + i, i]
	f["long_3000.md"] = big + "```\n"
	return f


func run(ctx) -> void:
	app = ctx.get_scene_root()
	if not app.has_method("select_domain"):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	var phone: bool = app.is_phone()
	form = "phone" if phone else ("tablet" if DccTheme.is_tablet() else "desktop")
	tag = OS.get_environment("VTW_TAG") if OS.get_environment("VTW_TAG") != "" else "run"
	ctx.log("form: %s, canvas %s, tag %s" % [form, str(ctx.get_scene_root().get_viewport().get_visible_rect().size), tag])
	if phone:
		var nw := await _wait_for(ctx, "+ NEW WORLD")
		await _click_entry(ctx, nw)
		var cancel := await _wait_for(ctx, "CANCEL")
		await _click_entry(ctx, cancel)
		await ctx.wait(1.0)
	else:
		var cont := await _wait_for(ctx, "Continue without a world")
		if not cont.is_empty():
			await _click_entry(ctx, cont)
		await ctx.wait(0.5)

	# (1) a new test world and the scratch copy of the vault
	bridge.generate({"seed": 483920, "width_km": 800.0, "grid_w": 256, "grid_h": 192, "archetype": "", "villages": true, "sea_level": 0.45})
	var t0 := Time.get_ticks_msec()
	await ctx.wait(0.2)
	while bool(bridge.generating) and Time.get_ticks_msec() - t0 < 300000:
		await ctx.wait(0.25)
	await ctx.wait(2.0)
	_check(ctx, "a world exists", bool(bridge.has_world))
	var want := _expected(_real)
	var want_blocks := 0
	var want_items := 0
	for r in want:
		want_blocks += int(want[r]["blocks"])
		want_items += int(want[r]["items"])
		ctx.log("EXPECT %s: %d block(s), %d item line(s)" % [r, want[r]["blocks"], want[r]["items"]])
	ctx.log("EXPECT total: %d note(s) with a chronos fence, %d block(s), %d item line(s)" % [want.size(), want_blocks, want_items])
	var md_total := 0
	var stack := [""]
	while not stack.is_empty():
		var rel: String = stack.pop_back()
		var d := DirAccess.open(_real.path_join(rel))
		for s in d.get_directories():
			stack.append(rel.path_join(s) if rel != "" else s)
		for f in d.get_files():
			if f.to_lower().ends_with(".md"):
				md_total += 1
	var con: Dictionary = bridge.vault_connect(_real, "chronos check copy")
	_check(ctx, "the scratch copy connects", bool(con.get("ok", false)), str(con))
	ChronosItemsO.invalidate_scan()

	# (2) the scan, paged like the strip's, against the independent count
	var sc := _scan_all()
	_check(ctx, "the scan runs to the end", bool(sc.get("ok", false)), str(sc.get("error", "")))
	var cands: Array = sc.get("candidates", [])
	ctx.log("SCAN read %d of %d .md notes in %d page(s); %d candidate(s)" % [int(sc.get("scanned", 0)), md_total, int(sc.get("pages", 0)), cands.size()])
	_check(ctx, "the scan read every .md note on disk", int(sc.get("scanned", 0)) == md_total, "%d vs %d" % [int(sc.get("scanned", 0)), md_total])
	var by_form := {}
	var got_chronos := {}
	for c in cands:
		var cd: Dictionary = c
		by_form[cd["form"]] = int(by_form.get(cd["form"], 0)) + 1
		ctx.log("CAND %s | %s #%d | %d event(s), %d skipped | years %s..%s | %s" % [cd["rel"], cd["form"], int(cd["ordinal"]), int(cd["count"]), int(cd["skipped"]), str(cd.get("year_min", "-")), str(cd.get("year_max", "-")), cd["standing"]])
		if cd["form"] == "chronos":
			var g: Dictionary = got_chronos.get(cd["rel"], {"blocks": 0, "items": 0, "skipped": 0})
			g["blocks"] += 1
			g["items"] += int(cd["count"])
			g["skipped"] += int(cd["skipped"])
			got_chronos[cd["rel"]] = g
	ctx.log("SCAN candidates by form: %s" % str(by_form))
	_check(ctx, "the same notes carry chronos blocks (scan vs independent count)", got_chronos.keys().size() == want.size() and want.keys().all(func(k): return got_chronos.has(k)), "%s vs %s" % [str(got_chronos.keys()), str(want.keys())])
	for r in want:
		var g: Dictionary = got_chronos.get(r, {"blocks": -1, "items": -1, "skipped": 0})
		_check(ctx, "%s: blocks %d found %d" % [r, want[r]["blocks"], g["blocks"]], int(g["blocks"]) == int(want[r]["blocks"]))
		_check(ctx, "%s: item lines %d found %d (skipped %d)" % [r, want[r]["items"], g["items"], g["skipped"]], int(g["items"]) == int(want[r]["items"]) and int(g["skipped"]) == 0)

	# (3) the strip, the badge and the prompt, then Import onto the world by real clicks
	app.select_domain("civilization")
	await ctx.wait(1.0)
	if phone:
		await _click_ctl(ctx, app._tl_phone_button)
	else:
		for b in app.timeline_row.find_children("*", "Button", true, false):
			if (b as Button).tooltip_text.begins_with("Expand the timeline") and (b as Control).is_visible_in_tree():
				await _click_ctl(ctx, b)
				break
	await ctx.wait(2.5)
	_check(ctx, "the ladder is on the strip", _ladder() != null)
	if _ladder() == null:
		ctx.error("no ladder")
		return
	var lad := _ladder()
	var badge: Button = lad.find_child("TimelinesBadge", true, false)
	for k in 80:
		if badge.visible and badge.text.contains("vault timeline"):
			break
		await ctx.wait(0.5)
	ctx.log("BADGE '%s' attention %d (scan found %d candidate(s))" % [badge.text, ChronosItemsO.attention_count(), cands.size()])
	_check(ctx, "the passive badge counts every candidate the scan found", ChronosItemsO.attention_count() == cands.size(), "%d vs %d" % [ChronosItemsO.attention_count(), cands.size()])
	var p := await _open_prompt(ctx)
	_check(ctx, "pressing the badge opens the prompt", p != null)
	if p == null:
		ctx.error("no prompt")
		return
	await _cap(ctx, "prompt_list", p.get_child(0))
	var lines: Array = p.find_children("Line", "Button", true, false)
	ctx.log("PROMPT lists %d line(s)" % lines.size())
	for r in want:
		var base: String = r.get_file().get_basename()
		var ln := _line(p, base)
		_check(ctx, "the prompt lists the chronos note by its name (%s)" % r, ln != null)
		if ln == null:
			continue
		await _click_ctl(ctx, ln)
		p = _prompt()
		await _click_ctl(ctx, _vis(p, "Choice_import"))
		var opt: OptionButton = _vis(p, "Entity")
		_check(ctx, "Import opens the entity picker with the world first", opt != null and String(opt.get_item_text(0)).contains("the world"))
		if opt == null:
			continue
		await _pick_world(ctx, opt)
		bridge._set_dirty(false)
		await _click_ctl(ctx, _vis(p, "Apply"))
		await ctx.wait(1.0)
		var imp := _rows(r, "Imported")
		_check(ctx, "%s: import put %d rows on the world (found %d)" % [r, want[r]["items"], imp.size()], imp.size() == int(want[r]["items"]))
		_check(ctx, "every row is the world's own (no entity)", imp.size() > 0 and imp.all(func(i): return not (i as Dictionary).has("entity_kind") and not (i as Dictionary).has("entity_id")))
		_check(ctx, "the decision reads import, onto the world", String(_decision(r).get("previous", "")) == "import" and String(_decision(r).get("decided_kind", "")) == "world")
		var per := {}
		for i in imp:
			var ek := String((i as Dictionary).get("ev_kind", "event"))
			per[ek] = int(per.get(ek, 0)) + 1
		ctx.log("IMPORTED %s: by ev_kind %s" % [r, str(per)])
		await _cap(ctx, "prompt_imported", _prompt().get_child(0) if _prompt() != null else null)
	await _close_prompt(ctx)

	# (4) the strip shows the imported periods and events
	await ctx.wait(1.5)
	if _level() == 0:
		var up := await _wait_for(ctx, "tap to expand")
		if not up.is_empty():
			await _click_entry(ctx, up)
			await ctx.wait(1.5)
	lad = _ladder()
	var cv := _canvas()
	var rng: Dictionary = app.tl_range()
	var imp_all: Dictionary = bridge.world_gen.timeline_items({"kinds": PackedStringArray(["Imported"])})
	var rows_all: Array = imp_all.get("items", [])
	var n_period := rows_all.filter(func(i): return String((i as Dictionary).get("ev_kind", "")) == "period").size()
	var n_point := rows_all.filter(func(i): return String((i as Dictionary).get("ev_kind", "")) == "point").size()
	var n_range := rows_all.filter(func(i): return (i as Dictionary).has("end_year") and String((i as Dictionary).get("ev_kind", "")) != "period").size()
	ctx.log("STRIP count line '%s'; level %d; track %s; canvas bands %d, events %d; imported rows %d (periods %d, ranges %d, points %d)" % [lad._count.text, _level(), str(rng), (cv.bands as Array).size(), (cv.events as Array).size(), rows_all.size(), n_period, n_range, n_point])
	_check(ctx, "the strip count line counts the imported periods", lad._count.text.contains("%d period" % n_period), lad._count.text)
	_check(ctx, "the strip canvas draws one band per imported period", (cv.bands as Array).size() == n_period, "%d vs %d" % [(cv.bands as Array).size(), n_period])
	_check(ctx, "the strip canvas carries every imported non-period row that reaches the axis", (cv.events as Array).size() == rows_all.size() - n_period, "%d vs %d" % [(cv.events as Array).size(), rows_all.size() - n_period])
	await _cap(ctx, "strip_imported", _ladder())
	var path: String = ProjectSettings.globalize_path("user://cvc_save.zip")
	_check(ctx, "the test world saves to a scratch file", bool(bridge.save_project(path)), path)
	var ok_open: bool = bridge.load_save(path)
	await ctx.wait(3.0)
	ChronosItemsO.invalidate_scan()
	_check(ctx, "reopened: the imported rows stand", bool(ok_open) and (bridge.world_gen.timeline_items({"kinds": PackedStringArray(["Imported"])}).get("items", []) as Array).size() == rows_all.size())

	# (5) the edge folder: information, not checks
	DirAccess.make_dir_recursive_absolute(EDGE)
	var files := _edge_files()
	for k in files:
		var fh := FileAccess.open(EDGE.path_join(k), FileAccess.WRITE)
		fh.store_string(files[k])
		fh.close()
	bridge.vault_connect(EDGE, "chronos edge")
	ChronosItemsO.invalidate_scan()
	var es := _scan_all()
	var seen := {}
	for c in es.get("candidates", []):
		var cd: Dictionary = c
		var key: String = cd["rel"]
		var arr: Array = seen.get(key, [])
		arr.append("%s#%d:%d ev/%d skipped" % [cd["form"], int(cd["ordinal"]), int(cd["count"]), int(cd["skipped"])])
		seen[key] = arr
	var names := files.keys()
	names.sort()
	for k in names:
		ctx.log("EDGE %s -> %s" % [k, str(seen.get(k, "NOTHING FOUND"))])
	ctx.log("RESULT %s %s: %d checks, %d failed" % [form, tag, _checks, _fails])
	if _fails > 0:
		ctx.error("%d checks failed" % _fails)
