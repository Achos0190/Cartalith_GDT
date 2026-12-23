extends RefCounted
## Audit X-18 (`MENU_FUNCTION_AUDIT.md`, 2026-11-29): a pin of `File ▸ Change locations…` was dead, because a row
## added without an id took its index as its id and File's "asset packs" readout (index 17) shared `menu:17`.
## On the real desktop shell this checks: no readout shares its `menu:<id>` key with a pinnable row (two readouts keep
## a small id on purpose, inside unpinnable ladder popups); every pinnable row's key resolves to itself (`find_pin`);
## Deselect and Atlas cache ▸ Export atlas no longer share an id; then it pins Change locations the way the
## right-click and Customise paths store it, clicks the chip the bar draws with the mouse, and asserts the storage
## dialog opened. Prints every pinnable key ("KEY|") so a before/after diff of the pinnable set can be taken.
## Lines start "X18|"; a failed check prints "FAIL".
## Protects: `menus.gd::_no_command_id` (and `_todo`/`_readout`/`_signpost`), `command_index.gd::find_pin`.
## IA-3: the pin is an OLD one (`menu:17`, Change locations…, a row IA-3 removed); it must read as `menu:56` and the
## chip must open the same dialog. Mutant for that half: `"menu:17": "menu:56",` deleted from `PIN_KEY_MOVES`.
## Mutant: `_readout`'s `p.add_item(text, _no_command_id())` back to `p.add_item(text)`; the shared-key check goes red (File's readout takes menu:17).

var _ctx
var _app
var _fails := 0


func _l(s: String) -> void:
	_ctx.log("X18|%s" % s)


func _check(ok: bool, what: String) -> void:
	if not ok:
		_fails += 1
	_l("%s|%s" % ["PASS" if ok else "FAIL", what])


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	_check(not DccTheme.is_phone() and not DccTheme.is_tablet(), "booted as a desktop")
	for _i in 80:
		var hit := false
		for e in DriveCtx.dump_ui(ctx, "Continue without a world"):
			if str(e["text"]) == "Continue without a world":
				var r: Array = e["rect"]
				await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
				hit = true
		if hit:
			break
		await ctx.wait(0.25)
	await ctx.wait(1.0)
	## Set-up only, as the audit's drive did: the quick bar draws its chips over a world.
	_app.bridge.generate({"seed": 4242, "width_km": 400.0, "grid_w": 256, "grid_h": 160,
		"archetype": "", "villages": true, "sea_level": 0.45}, true)
	while _app.bridge.generating:
		await ctx.wait(0.25)
	await ctx.wait(2.0)
	var idx := CommandIndex.new()
	idx.build(_app, _app.bridge)
	var rows: Array = idx.all()
	var pin_keys := {}
	for r in rows:
		if bool(r.get("pinnable", false)):
			pin_keys[String(r["pin_key"])] = true
	var shared_readouts := 0
	var pinnable := 0
	var bad: PackedStringArray = []
	var keys: PackedStringArray = []
	var deselect_id := -1
	var atlas_id := -1
	for r in rows:
		var t := String(r.get("title", ""))
		if t == "Deselect":
			deselect_id = int(r.get("_id", -1))
		if t == "Export atlas":
			atlas_id = int(r.get("_id", -1))
		if String(r.get("kind", "")) == "readout" and pin_keys.has(String(r["pin_key"])):
			shared_readouts += 1
			_l("SHARED|%s ▸ %s %s" % [r["group"], t, r["pin_key"]])
		if not bool(r.get("pinnable", false)):
			continue
		pinnable += 1
		keys.append("%s=%s ▸ %s" % [r["pin_key"], r["group"], t])
		var got := idx.find_pin(String(r["pin_key"]))
		if String(got.get("title", "")) != t or String(got.get("group", "")) != String(r["group"]):
			bad.append("%s ▸ %s [%s] -> %s ▸ %s" % [r["group"], t, r["pin_key"], got.get("group", "-"), got.get("title", "-")])
	keys.sort()
	for k in keys:
		_l("KEY|%s" % k)
	## IA-0's bar: `menu:` keys carried by two or more rows (15 on the audit's tree). Listed, not asserted: the
	## remainder is ladder and data-list popups numbered from 0 (unpinnable by `CommandIndex._is_index_popup`).
	var by_key := {}
	for r in rows:
		var k := String(r.get("pin_key", ""))
		if k.begins_with("menu:"):
			if not by_key.has(k):
				by_key[k] = []
			(by_key[k] as Array).append("%s ▸ %s%s" % [r["group"], r["title"], " (pinnable)" if bool(r.get("pinnable", false)) else ""])
	var shared := 0
	for k in by_key:
		if (by_key[k] as Array).size() > 1:
			shared += 1
			_l("SHAREDKEY|%s|%s" % [k, " ;; ".join(by_key[k])])
	_l("SHAREDKEYS|%d" % shared)
	_l("INDEX|rows=%d pinnable=%d" % [rows.size(), pinnable])
	_check(rows.size() > 300 and pinnable > 50, "the index is populated (rows=%d pinnable=%d)" % [rows.size(), pinnable])
	_check(shared_readouts == 0, "no readout shares a pinnable row's key (%d do)" % shared_readouts)
	_check(bad.is_empty(), "every pinnable key resolves to its own row (%s)" % " ;; ".join(bad))
	## IA-3 (Q3): File ▸ Change locations… is gone, so no row carries `menu:17`; its stored pins read as `menu:56`
	## (Preferences ▸ Storage locations…, the same dialog) through `DccSettings.PIN_KEY_MOVES`.
	_check(idx.find_pin("menu:17").is_empty(), "IA-3: no row carries menu:17 any more")
	_check(String(idx.find_pin("menu:56").get("title", "")) == "Storage locations", "menu:56 resolves to Storage locations")
	_check(deselect_id == 82 and atlas_id == -1, "Deselect 82, and Export atlas (89) not offered (got %d, %d)" % [deselect_id, atlas_id])

	## The pin, stored the way `quick_bar_menu_pin.gd::_on_choice` stores it, then clicked with the mouse.
	var why := DccSettings.quick_bar_add("bar", "menu:17", "Change locations")
	_app._quick_bar.refresh()   ## what `quick_bar_menu_pin.gd::_on_choice` does after its add
	await ctx.wait(1.0)
	var chip := {}
	## The chip draws the live row's title, elided ("Storage locatio…", measured 2026-11-29), so match its start.
	for e in DriveCtx.dump_ui(ctx, "loc"):
		if String(e["class"]).contains("Button") and (String(e["text"]).begins_with("Change loc") or String(e["text"]).begins_with("Storage loc")):
			chip = e
	_l("CHIP|add='%s' %s" % [why, str(chip)])
	_check(not chip.is_empty() and bool(chip.get("enabled", false)), "the bar draws an enabled chip for the old pin (%s)" % str(chip.get("text", "none")))
	await ctx.capture("x18_desktop_pin_chip")
	var opened := false
	if not chip.is_empty():
		var r: Array = chip["rect"]
		await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
		await ctx.wait(1.0)
		for w in _app.find_children("*", "Window", true, false):
			if (w as Window).visible and String((w as Window).title).to_lower().contains("location"):
				opened = true
				_l("DIALOG|%s" % (w as Window).title)
		await ctx.capture("x18_desktop_pin_clicked")
	_check(opened, "clicking the chip opened the storage-locations dialog")
	_l("PINS|%s" % str(DccSettings.quick_bar_value("bar")))
	_check(str(DccSettings.quick_bar_value("bar")).contains("menu:56"), "IA-3: the stored old pin reads as menu:56")
	DccSettings.quick_bar_remove("bar", "menu:56")
	_l("DONE fails=%d" % _fails)
