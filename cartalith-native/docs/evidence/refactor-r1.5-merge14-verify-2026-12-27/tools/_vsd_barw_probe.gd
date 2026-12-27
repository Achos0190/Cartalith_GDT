extends Node
## Verifier (2026-12-27): menu bar width with a world's generated name; runs on base and head alike.
##   --path . --resolution WxH res://_vsd_barw_probe.tscn -- [--force-touch] [--ui 1.5] [--seed N]
var _app: Node

func _arg(n: String, d: String = "") -> String:
	var a := OS.get_cmdline_user_args()
	var i := a.find(n)
	return a[i + 1] if i >= 0 and i + 1 < a.size() else d

func _settle(n: int = 6) -> void:
	for _i in n:
		await get_tree().process_frame

func _ready() -> void:
	if _arg("--ui") != "":
		DccSettings.set_ui_scale(float(_arg("--ui")))
	get_tree().create_timer(200.0).timeout.connect(func() -> void: get_tree().quit(2))
	_app = load("res://shell/app.tscn").instantiate()
	add_child(_app)
	await get_tree().create_timer(1.5).timeout
	for c in _app.find_children("*", "AcceptDialog", true, false):
		(c as Window).hide()
	var b = _app.bridge
	for s in _arg("--seed", "4242,24601,7,99,123456789").split(","):
		b.generate({"seed": int(s), "width_km": 2400.0, "grid_w": 128, "grid_h": 96,
			"archetype": "", "villages": true, "sea_level": 0.45}, true)
		await _settle(2)
		while bool(b.generating):
			await _settle(10)
		await _settle(40)
		var row: Control = (_app._menu_undo_btn as Control).get_parent()
		var off := PackedStringArray()
		for x in row.find_children("*", "BaseButton", true, false):
			var c := x as Control
			if c.is_visible_in_tree() and not get_tree().root.get_visible_rect().grow(0.5).encloses(c.get_global_rect()):
				off.append("'%s' %s" % [(x as Button).text, str(c.get_global_rect())])
		print("MEAS screen %s name '%s' row min %.0f off %s" % [str(get_tree().root.get_visible_rect().size), _app.status_slot_text("top_world"), row.get_combined_minimum_size().x, str(off)])
	print("RESULT: done")
	get_tree().quit(0)
