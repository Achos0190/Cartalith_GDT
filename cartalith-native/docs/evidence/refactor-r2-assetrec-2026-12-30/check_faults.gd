extends SceneTree
## The faults the independent check found, each as one line per save: which items the project's record holds.
##   godot --headless --path <project copy> --script <this file> -- --out <empty scratch folder>
## Run it with a scratch APPDATA. It prints and judges nothing: the README's "Independent check" says what is right.
## It must never be given a real library or save: it makes its own under `--out`.
const REC := "library/assets.json"
const HILL := "icons:hill"
var out := ""

## A small picture that depends on `n`, so two numbers are two pictures.
func pic(n: int) -> PackedByteArray:
	var im := Image.create(16, 16, false, Image.FORMAT_RGBA8)
	for y in 16:
		for x in 16:
			im.set_pixel(x, y, Color8((n * 37 + x * 9) % 256, (n * 91 + y * 5) % 256, n % 256, 255))
	return im.save_png_to_buffer()

## A small world with nothing in its library, as New World makes it.
func world(n: int) -> WorldGen:
	var g := WorldGen.new()
	g.generate_sized(n, 640.0, 96, 64)
	return g

## Opens as the shell does: the project, then its library record.
func open(g: WorldGen, file: String) -> void:
	var r: Dictionary = g.project_open(out.path_join(file))
	if not r.ok:
		print("OPEN FAILED ", r)
	var t := String((r.get("documents", {}) as Dictionary).get(REC, ""))
	if t != "":
		g.asset_library_restore_document(t)

## Saves as every save path of the shell does, and prints the record's items per slot.
func save(g: WorldGen, file: String, what: String) -> void:
	var p := out.path_join(file)
	var r: Dictionary = g.project_save_with_documents(p, g.project_engine_built_documents())
	var z := ZIPReader.new()
	if not r.ok or z.open(p) != OK:
		print("SAVE FAILED ", r)
		return
	var text := z.read_file(REC).get_string_from_utf8() if z.file_exists(REC) else ""
	z.close()
	var v = JSON.parse_string(text) if text != "" else null
	var line := text if text != "" else "no record"
	if v is Dictionary and v.slots is Array:
		line = ""
		for s in v.slots:
			line += "%s %s  " % [s.id, s.items.map(func(i): return i.get("name", "?"))]
	print(what, ": ", line)

func _init() -> void:
	var a := OS.get_cmdline_user_args()
	out = a[a.find("--out") + 1]
	DirAccess.make_dir_recursive_absolute(out)
	var g := world(11)
	g.as_import_item(HILL, "hill1.png", pic(1))
	g.as_import_item(HILL, "hill2.png", pic(2))
	save(g, "p.ctl", "the project")

	# A: the project on a device without its pictures; the user imports one again and then takes it away or changes it.
	for act in ["delete", "replace", "rename", "move"]:
		g = WorldGen.new()
		open(g, "p.ctl")
		g.as_import_item(HILL, "hill1.png", pic(1))
		match act:
			"delete": g.as_remove_item(HILL, 0)
			"replace":
				g.as_import_item(HILL, "better.png", pic(3))
				g.as_remove_item(HILL, 0)
			"rename": g.as_batch_rename([HILL], "Village")
			"move": g.as_move_item(HILL, 0, "icons:mountain")
		save(g, "a.ctl", "A, brought back, then " + act)

	# B: one device that has every picture; they are renamed while another world is open.
	g = WorldGen.new()
	g.as_import_item(HILL, "hill1.png", pic(1))
	g.as_import_item(HILL, "hill2.png", pic(2))
	for i in 3:
		g.generate_sized(20 + i, 640.0, 96, 64)
		g.as_batch_rename([HILL], "Name%d" % i)
		open(g, "p.ctl")
		save(g, "p.ctl", "B, round %d" % (i + 1))

	# C: a record this build cannot read, in a project the user then adds a picture to.
	g = world(12)
	var d: Dictionary = g.project_engine_built_documents()
	d[REC] = '{"version":9,"slots":{"oak":[]}}'
	g.project_save_with_documents(out.path_join("c.ctl"), d)
	g = WorldGen.new()
	open(g, "c.ctl")
	g.as_import_item(HILL, "mine.png", pic(5))
	save(g, "c2.ctl", "C, a picture added to it")

	# D (second check), a known limit and no fault: device A's picture is not on device B, whose own picture had the same name
	# before it was renamed. The record has no key, so the two cannot be told apart (README, "What it cannot do").
	g = world(13)
	g.as_import_item(HILL, "hill", pic(1))
	save(g, "d.ctl", "D (known limit), the project of device A")
	for act in ["delete", "rename", "move"]:
		g = WorldGen.new()
		g.as_import_item(HILL, "hill", pic(7))
		g.as_batch_rename([HILL], "Castle")
		open(g, "d.ctl")
		match act:
			"delete": g.as_remove_item(HILL, 0)
			"rename": g.as_batch_rename([HILL], "Fort")
			"move": g.as_move_item(HILL, 0, "icons:mountain")
		save(g, "d2.ctl", "D (known limit), device B's own Castle_01, then " + act)

	# E (second check): a slot renamed while another world is open, then changed with the project open.
	g = world(14)
	var slot: String = g.as_add_custom_slot("Oak", "Trees").uid
	g.as_import_item(slot, "oak1", pic(1))
	save(g, "e.ctl", "E, the project")
	g.generate_sized(24, 640.0, 96, 64)
	slot = g.as_batch_rename([slot], "Beech").remap[slot]
	open(g, "e.ctl")
	g.as_batch_tag([slot], "tall")
	save(g, "e2.ctl", "E, renamed while closed, tagged with it open")
	slot = g.as_batch_rename([slot], "Elm").remap[slot]
	save(g, "e2.ctl", "E, renamed again with it open")
	quit(0)
