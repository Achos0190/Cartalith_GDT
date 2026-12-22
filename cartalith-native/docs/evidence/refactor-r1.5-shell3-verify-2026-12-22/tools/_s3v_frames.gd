extends Node
## Every town's opening frame as the shell in this copy computes it, as the raw bytes of its four numbers. Run on the base shell
## and on the merged one with the same library, then compared by `frames_cmp.py`. usage: -- <seed> <out file>
func _ready() -> void:
	var a := OS.get_cmdline_user_args()
	var root := SubViewport.new()
	root.size = Vector2i(1600, 900)
	add_child(root)
	var app: Node = load("res://shell/app.tscn").instantiate()
	root.add_child(app)
	await get_tree().create_timer(1.4).timeout
	app.bridge.generate({"seed": int(a[0]), "width_km": 800.0, "grid_w": 384, "grid_h": 288, "archetype": "", "villages": true})
	while app.bridge.generating:
		await get_tree().create_timer(0.25).timeout
	await get_tree().create_timer(1.0).timeout
	var f := FileAccess.open(a[1], FileAccess.WRITE)
	var n := 0
	for k in app.bridge.settlements().size():
		var got: Array = app.bridge.urban_layouts(PackedInt32Array([k]))
		if got.is_empty():
			continue
		var r := CityViewerWindow.fit_box(got[0])
		f.store_line("%d %s %s" % [k, var_to_bytes(r).hex_encode(), r])
		n += 1
	f.close()
	print("FRAMES RESULT %d towns" % n)
	get_tree().quit(0)
