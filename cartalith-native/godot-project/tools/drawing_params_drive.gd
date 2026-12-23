extends Node
## Drive (2026-12-23): a parameter the map is drawn from, written WITHOUT a Generate, must leave one picture on screen, not an old map
## with new tiles on it. Windowed; the scene is `drawing_params_drive.tscn`. For each key: write it through `EngineBridge.param_set`
## (every dialog's setter), let the shell settle, take the map; then zoom out and in (new tiles over the map) and take the whole map; then
## draw both views again by force. What stood on screen must equal the forced picture. Prints `DRV ok|FAIL <key> ...` and ends with a count.
## Usage: godot --path <copy> res://tools/drawing_params_drive.tscn -- --out <dir> [--vp 1600x900] [--force-touch]
var app; var b; var _vp: SubViewport; var out := ""
## Key and the value written; `peak_auto` alone changes nothing drawn until a Generate, so it is the control that must move nothing.
const WRITES := [["peak_m", 2500.0], ["peak_auto", true], ["climate.lapse_rate", 9.5], ["planet.g", 14.0], ["passes.glacial_snowline", 0.5], ["lake_balance", null], ["peak_m", 9000.0]]

func arg(n: String, d := "") -> String:
	var a := OS.get_cmdline_user_args()
	var i := a.find(n)
	return a[i + 1] if i >= 0 and i + 1 < a.size() else d

func shot() -> Image:
	await RenderingServer.frame_post_draw
	return _vp.get_texture().get_image().get_region(Rect2i(app.viewport.get_global_rect()))

## Until the map area has not changed for 40 frames (longer than the 0.25 s the shell waits after a write); says so when it runs out.
func settle() -> Image:
	var last := PackedByteArray()
	var same := 0
	var t0 := Time.get_ticks_msec()
	var im: Image = null
	while same < 40:
		im = await shot()
		var d := im.get_data()
		same = same + 1 if d == last else 0
		last = d
		if Time.get_ticks_msec() - t0 > 60000:
			print("DRV FAIL settle timed out")
			break
	return im

## Share of pixels (every third) that differ by more than 6 of 255 in a channel, in percent.
func moved(a: Image, c: Image) -> float:
	var n := 0
	var k := 0
	for y in range(0, a.get_height(), 3):
		for x in range(0, a.get_width(), 3):
			var p := a.get_pixel(x, y)
			var q := c.get_pixel(x, y)
			n += 1
			if maxi(maxi(absi(p.r8 - q.r8), absi(p.g8 - q.g8)), absi(p.b8 - q.b8)) > 6:
				k += 1
	return 100.0 * k / n

func zoom_in() -> Image:
	var g: Vector2i = b.grid_size()
	app.viewport.zoom_step(5.0)
	app.viewport.move_view_to(g.x * 0.14, g.y * 0.2)
	return await settle()

func forced() -> Image:
	app.viewport.map_view.texture = b.color_texture()
	app.viewport.invalidate_lod_tiles()
	return await settle()

func _ready() -> void:
	get_tree().create_timer(900.0).timeout.connect(func(): print("DRV FAIL watchdog"); get_tree().quit(3))
	out = arg("--out")
	DirAccess.make_dir_recursive_absolute(out)
	var s := arg("--vp", "1600x900").split("x")
	_vp = SubViewport.new()
	_vp.size = Vector2i(int(s[0]), int(s[1]))
	_vp.gui_embed_subwindows = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_vp)
	app = load("res://shell/app.tscn").instantiate()
	_vp.add_child(app)
	await get_tree().create_timer(2.0).timeout
	b = app.bridge
	for n in ["open_project_dialog", "phone_project_picker"]:
		if n in app and app.get(n) != null:
			app.get(n).hide()
	b.param_set("use_gpu", false)
	b.generate({"seed": 810621, "width_km": 800.0, "grid_w": 1024, "grid_h": 656})
	for i in 6:
		await get_tree().process_frame
	while b.generating:
		await get_tree().process_frame
	for l in ["settlements", "roads", "sea_routes", "labels", "landmarks", "territory", "provinces", "coast", "conflicts", "pois", "icons"]:
		app.viewport.set_layer_visible(l, false)
	await settle()
	var bad := 0
	for w in WRITES:
		app.viewport.reset_view()
		await settle()
		var before: Image = await zoom_in()
		var v = w[1] if w[1] != null else not bool(b.param_get(w[0]))
		if not b.param_set(w[0], v):
			print("DRV FAIL ", w[0], " refused")
			bad += 1
			continue
		var still: Image = await settle()
		app.viewport.reset_view()
		await settle()
		var again: Image = await zoom_in()
		var want: Image = await forced()
		var a := moved(still, want)
		var c := moved(again, want)
		var ok := a < 0.5 and c < 0.5
		bad += 0 if ok else 1
		still.save_png("%s/%s_%s_still.png" % [out, w[0].replace(".", "_"), v])
		print("DRV ", "ok" if ok else "FAIL", " ", w[0], " = ", v, " | left standing against drawn again ", snappedf(a, 0.01), " % | zoomed out and in ", snappedf(c, 0.01), " % | the write moved ", snappedf(moved(before, want), 0.01), " %")
	print("DRV DONE bad ", bad)
	get_tree().quit(0 if bad == 0 else 1)
