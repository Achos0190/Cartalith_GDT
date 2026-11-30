extends Node
## Host for any `func run(ctx)` drive script at a handset's real pixel size (Ruling IN item 4's 1080 x 2340 at density 2.8125 phone
## runs; `phscale_vp_host.gd` does the same for the phone audit only). The shell runs inside a SubViewport of `--vp WxH` with its
## subwindows embedded (the `_phonescale_probe.gd` pattern), so a 1080 x 2340 phone can be driven on a 1050 px monitor, where a real
## window that size cannot open. The script is run unchanged through `_Ctx`, a stand-in for Fennara's runtime context with the calls
## the town-title and vault drives and `DriveCtx` use (`get_scene_root`, `log`, `error`, `wait`, `frame`, `capture`). Input reaches the
## shell by `SubViewport.push_input` (the drives push to `app.get_viewport()`). Windowed, never `--headless`.
##   godot --path <scratch copy> --resolution 540x1000 res://tools/drive_vp_host.tscn -- --vp 1080x2340 --force-touch --density 2.8125 \
##         --drive res://tools/town_title_drive.gd --out DIR
## Exit 0 when the script printed no `FAIL` line, 1 otherwise, 2 when it could not run. Writes only under `--out` (and what the drive
## writes under `user://`, the scratch APPDATA).

var _vp: SubViewport
var _out := ""
var _fails := 0


class _Ctx extends RefCounted:
	var host: Node
	var app: Node

	func get_scene_root() -> Node:
		return app

	func log(m: String, _d: Dictionary = {}) -> void:
		print(m)
		if m.begins_with("FAIL"):
			host._fails += 1

	func error(m: String) -> void:
		print("FAIL ctx.error: " + m)
		host._fails += 1

	func wait(s: float) -> void:
		await host.get_tree().create_timer(s).timeout

	## The SubViewport's frame (the shell's own pixels), as Fennara's `frame()` returns the game's.
	func frame(_max_res: int = 0) -> Image:
		await RenderingServer.frame_post_draw
		return host._vp.get_texture().get_image()

	## Saves the frame as `<out>/<label>.png` and returns its path, as Fennara's capture does.
	func capture(label: String, _max_res: int = 0) -> Dictionary:
		var img: Image = await frame()
		var path: String = "%s/%s.png" % [host._out, label]
		img.save_png(path)
		return {"path": path}


func _ready() -> void:
	var size := Vector2i(1080, 2340)
	var drive := ""
	var a := OS.get_cmdline_user_args()
	var i := 0
	while i < a.size():
		if a[i] == "--vp" and i + 1 < a.size():
			var wh := String(a[i + 1]).split("x")
			size = Vector2i(int(wh[0]), int(wh[1]))
			i += 2
		elif a[i] == "--out" and i + 1 < a.size():
			_out = String(a[i + 1])
			i += 2
		elif a[i] == "--drive" and i + 1 < a.size():
			drive = String(a[i + 1])
			i += 2
		elif a[i] == "--density" and i + 1 < a.size():
			i += 2   ## read by the shell itself
		elif a[i] == "--force-touch" or String(a[i]).begins_with("--density="):
			i += 1   ## the shell's own
		else:
			print("unknown argument: %s" % a[i])
			get_tree().quit(2)
			return
	if _out == "" or drive == "":
		print("--out DIR and --drive res://script.gd are required")
		get_tree().quit(2)
		return
	DirAccess.make_dir_recursive_absolute(_out)
	_vp = SubViewport.new()
	_vp.size = size
	_vp.gui_embed_subwindows = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_vp)
	var app: Node = load("res://shell/app.tscn").instantiate()
	_vp.add_child(app)
	await get_tree().create_timer(1.5).timeout
	var ctx := _Ctx.new()
	ctx.host = self
	ctx.app = app
	var script = load(drive).new()
	await script.run(ctx)
	get_tree().quit(1 if _fails > 0 else 0)
