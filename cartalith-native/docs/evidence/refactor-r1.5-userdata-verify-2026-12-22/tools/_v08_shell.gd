extends Node
## NQ-5 through the shell's own open path (`app._load_project`): what the user reads, desktop form. Args: --out DIR
func _ready() -> void:
	var app: Node = load("res://shell/app.tscn").instantiate() if ResourceLoader.exists("res://shell/app.tscn") else load("res://shell/app.gd").new()
	add_child(app)
	for i in 30:
		await get_tree().process_frame
	for n in ["sound", "maps", "flow", "no_height"]:
		var p := "C:/cw/fx08v/dam/%s.ctl" % n
		var h := FileAccess.get_sha256(p)
		var ok = await app._load_project(p, true)
		for i in 20:
			await get_tree().process_frame
		var found := []
		for l in app.find_children("*", "Label", true, false):
			if l.is_visible_in_tree() and (String(l.text).contains(n + ".ctl") or String(l.text).contains("damaged")):
				found.append(l.text)
		print("SHELL ", n, " opened ", ok, " dirty ", app.bridge.get("world_dirty"), " on screen ", found, " open_err ", app.bridge.get("last_open_error"), " untouched ", FileAccess.get_sha256(p) == h)
		await RenderingServer.frame_post_draw
		if DisplayServer.get_name() != "headless":
			get_viewport().get_texture().get_image().save_png("C:/cw/fx08v/out/shell_%s.png" % n)
	get_tree().quit(0)
