extends Node
## Host for `phscale_audit_drive.gd` at a handset's real pixel size: the shell runs inside a SubViewport of `--vp WxH`
## (the `_phonescale_probe.gd` pattern), so a 1080 x 2340 phone at density 2.8125 (unit 2.62, the owner's 6T class) can
## be audited on a 1050 px monitor, where a real window that size cannot open. The audit script is run unchanged
## through `_Ctx`, a stand-in for Fennara's runtime context with the four calls it and `DriveCtx` use
## (`get_scene_root`, `log`, `wait`, `capture`). Input reaches the shell by `SubViewport.push_input` (the audit's
## `_hosted` branch). Windowed, never `--headless` (frames come from the SubViewport's texture).
##   godot --path <scratch copy> res://tools/phscale_vp_host.tscn -- --vp 1080x2340 --force-touch --density 2.8125 --out DIR
## Exit 0 when the audit printed no BAD line, 1 otherwise, 2 when it could not run. Must never write outside `--out`.

var _vp: SubViewport
var _out := ""


class _Ctx extends RefCounted:
	var host: Node
	var app: Node
	var shots := 0

	func get_scene_root() -> Node:
		return app

	func log(m: String, _d: Dictionary = {}) -> void:
		print(m)

	func error(m: String) -> void:
		print("FAIL ctx.error: " + m)

	func wait(s: float) -> void:
		await host.get_tree().create_timer(s).timeout

	## Saves the SubViewport's frame as `<out>/<label>.png` and returns its path, as Fennara's capture does.
	func capture(label: String, _max_res: int = 0) -> Dictionary:
		await RenderingServer.frame_post_draw
		var img: Image = host._vp.get_texture().get_image()
		var path: String = "%s/%s.png" % [host._out, label]
		img.save_png(path)
		return {"path": path}


## Reads `--vp`, `--out` (and lets the shell read `--density` and `--force-touch`), hosts `app.tscn` in a SubViewport of
## that size with its subwindows embedded, runs the audit once and quits with its verdict.
func _ready() -> void:
	var size := Vector2i(1080, 2340)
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
		elif a[i] == "--density" and i + 1 < a.size():
			i += 2   ## read by the shell itself
		elif a[i] == "--force-touch" or String(a[i]).begins_with("--density="):
			i += 1   ## the shell's own
		else:
			print("unknown argument: %s" % a[i])
			get_tree().quit(2)
			return
	if _out == "":
		print("--out DIR is required")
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
	var audit = load("res://tools/phscale_audit_drive.gd").new()
	await audit.run(ctx)
	get_tree().quit(1 if int(audit.get("_bad")) > 0 else 0)
