extends Node
## Help > Credits says where gdext's source can be had (MPL-2.0 section 3.2), for the versions this build is made of, carries
## the Godot engine's licence with the notices and licence texts of its third-party parts, and the text stands inside the
## window on every form. Windowed, scratch APPDATA, window lock:
##   --path . --resolution WxH res://_credits_probe.tscn -- [--force-touch]
## The versions are read from `../Cargo.lock`, so a gdext upgrade that leaves the text behind turns this red.

var fails := 0


func _ok(what: String, cond: bool, detail := "") -> void:
	if not cond: fails += 1
	print("%s %s %s" % ["  PASS" if cond else "  FAIL", what, detail])


func _frames(n: int) -> void:
	for i in n: await get_tree().process_frame


## The version `Cargo.lock` pins for package `name_`; empty when it is not there.
func _locked(lock: String, name_: String) -> String:
	var m := RegEx.create_from_string('name = "%s"\\r?\\nversion = "([^"]+)"' % name_).search(lock)
	return "" if m == null else m.get_string(1)


func _ready() -> void:
	get_tree().create_timer(200.0).timeout.connect(func(): print("RESULT WATCHDOG"); get_tree().quit(3))
	var app: Node = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await _frames(40)
	var t0 := Time.get_ticks_msec()
	app.open_credits()
	await _frames(2)
	print("MEAS opened in %d ms" % (Time.get_ticks_msec() - t0))
	await _frames(20)
	var dlg: Window = app._credits_dialog
	var text: RichTextLabel = dlg.get_node("%CreditsText")
	var body := text.get_parsed_text()
	var lock := FileAccess.get_file_as_string(ProjectSettings.globalize_path("res://").path_join("../Cargo.lock"))
	var godot_v := _locked(lock, "godot")
	var api_v := _locked(lock, "gdextension-api")
	_ok("CONTROL: Cargo.lock was read", godot_v != "" and api_v != "", "godot %s, gdextension-api %s" % [godot_v, api_v])
	_ok("CONTROL: the window is open with its text", dlg.visible and body.length() > 2000, str(body.length()))
	_ok("the address of gdext's source is given", body.contains("https://github.com/godot-rust/gdext"))
	_ok("the built versions are named", body.contains("(godot %s, gdextension-api %s)" % [godot_v, api_v]))
	_ok("the published packages of those versions are given", body.contains("https://crates.io/crates/godot/%s" % godot_v)
		and body.contains("https://crates.io/crates/gdextension-api/%s" % api_v))
	## Words written here, so an empty answer from the engine cannot satisfy the checks against it.
	_ok("the Godot licence is there", body.contains("Godot Engine contributors") and body.contains("Permission is hereby granted, free of charge")
		and body.contains(Engine.get_license_text().strip_edges()))
	var missing: Array = []
	var parts: Array = Engine.get_copyright_info()
	for part: Dictionary in parts:
		if not body.contains(part["name"]):
			missing.append(part["name"])
		for files: Dictionary in part["parts"]:
			for who: String in files["copyright"]:
				if not body.contains(who):
					missing.append(who)
	_ok("every third-party part and copyright line is named (FreeType among them)", parts.size() > 20 and missing.is_empty() and body.contains("FreeType"),
		"%d parts, missing %s" % [parts.size(), missing.slice(0, 3)])
	var texts: Dictionary = Engine.get_license_info()
	var lost: Array = texts.keys().filter(func(k): return not body.contains(String(texts[k]).strip_edges()))
	_ok("every licence text is there, word for word", texts.size() > 5 and lost.is_empty(), "%d texts, missing %s" % [texts.size(), lost.slice(0, 3)])
	var scroll := text.get_parent() as ScrollContainer
	_ok("no line is wider than the text's room", text.get_content_width() <= scroll.size.x + 1.0, "%d in %.0f" % [text.get_content_width(), scroll.size.x])
	var need := dlg.get_contents_minimum_size() * dlg.content_scale_factor
	_ok("the window holds its content", need.x <= dlg.size.x + 1.0, "%s in %s" % [need, dlg.size])
	var a := OS.get_cmdline_user_args()
	if a.has("--shots"):
		scroll.scroll_vertical = int(scroll.get_v_scroll_bar().max_value)
		await _frames(8)
		get_viewport().get_texture().get_image().save_png(a[a.find("--shots") + 1])
	print("RESULT fails=%d" % fails)
	get_tree().quit(1 if fails > 0 else 0)
