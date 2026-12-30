## T5-a0: the answers of the `#[func]`s whose code moved to `cartalith-app`, printed for a comparison of two libraries.
##
##   Godot --headless --path <project copy> --script <this file> -- <a folder that exists>
##
## `ANSWER` lines must be equal between parent and step; `LIVE` lines hold figures of this moment (free space, memory), which
## `live.py` compares with what Windows says. Must never write a file or open a world.
extends SceneTree

func _initialize() -> void:
	var g: Object = ClassDB.instantiate("WorldGen")
	print("ANSWER archetypes ", g.get_archetypes())
	for a in ["earth", "SuperContinent", "archipelago", "volcanic", "rift", "nope", ""]:
		var ok: bool = g.apply_archetype(a)
		var p: Dictionary = g.get_params()
		var ws := {}
		for k in p:
			if str(k).begins_with("world_structure") or str(k).begins_with("tect."):
				ws[k] = p[k]
		print("ANSWER apply ", a, " ", ok, " ", ws.size(), " ", JSON.stringify(ws, "", true, true).sha256_text())
	var base: Dictionary = ClassDB.instantiate("WorldGen").get_params()
	# seed, width in km, target rows, named world, preview width, target width
	for c in [[7, 800.0, 656, "", 128, 1024], [51203, 800.0, 656, "", 1024, 1024], [51203, 40075.0, 512, "earth", 256, 1024],
			[3, 5000.0, 1024, "Archipelago", 200, 1024], [99, 2000.0, 300, "rift", 16, 512], [4, 12000.0, 700, "volcanic", 333, 1500],
			[5, 800.0, 656, "supercontinent", 64, 1024], [6, 800.0, 656, "nope", 128, 1024], [7, 800.0, 656, "", 15, 1024],
			[7, 800.0, 656, "", 1025, 2048], [7, -1.0, 656, "", 128, 1024], [7, NAN, 656, "", 128, 1024],
			[7, 800.0, 0, "", 128, 1024], [7, 800.0, 60000, "", 1024, 1024], [7, 800.0, 656, "", 128, 0]]:
		var q := base.duplicate()
		q["seed"] = c[0]; q["width_km"] = c[1]; q["grid_h"] = c[2]; q["archetype"] = c[3]
		_ask(g, str(c), q, c[4], c[5])
	# A request with a fault: a key left out, a key of the wrong kind, nothing at all.
	var full := base.duplicate()
	full["seed"] = 7; full["width_km"] = 800.0; full["grid_h"] = 656; full["archetype"] = ""
	for k in ["seed", "width_km", "grid_h", "archetype", "sea_level"]:
		var q := full.duplicate(); q.erase(k)
		_ask(g, "without " + k, q, 128, 1024)
		for bad in ["text", true, 3, 0.5, [1], null]:
			q = full.duplicate(); q[k] = bad
			_ask(g, k + " = " + str(bad), q, 128, 1024)
	_ask(g, "nothing", {}, 128, 1024)
	for path in ["", "C:/", "C:/no such folder/none.zip", OS.get_cmdline_user_args()[0], "Q:/none", "user://"]:
		print("LIVE free ", path, " | ", g.disk_free_bytes(path))
	print("LIVE memory ", OS.get_process_id(), " | ", ClassDB.class_call_static("WorldGen", "process_resident_bytes"))
	OS.delay_msec(4000)  # `live.py` reads this program's working set meanwhile
	quit(0)


## Both previews of one request: their sizes and the hash of their bytes. The reason of a refusal is printed by the function.
func _ask(g: Object, name: String, q: Dictionary, preview_w: int, target_w: int) -> void:
	var out := "ANSWER preview " + name
	for f in ["preview_land_mask", "preview_height_field"]:
		var b: PackedByteArray = g.call(f, q, preview_w, target_w)
		var h := HashingContext.new()
		h.start(HashingContext.HASH_SHA256)
		if b.size() > 0:
			h.update(b)
		out += " | %d %s" % [b.size(), h.finish().hex_encode().left(16)]
	print(out)
