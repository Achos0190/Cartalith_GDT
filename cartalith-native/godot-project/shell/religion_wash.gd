extends Node
## The religion layer (Ruling LC item 56): a wash in the colour of the leading religion of each area, strongest where
## nearly everyone follows it, hatched in the second religion's colour where the leader holds under about 60 %, with a
## legend. Owned by `ViewportHost`, which creates `view` (a `_raster()` in `_camera`, under the borders, names and pins)
## and calls `set_shown` / `refresh`.
##
## **It draws only what the engine says.** The data is `WorldGen.build_religion_layer`, and that is empty (a sentence and
## a button, no wash) until a faith run fits the world. The Rust side's `religion_layer_key` is polled while the layer is
## shown, so a run, a faction's religion edited, a regenerate, an undo or an opened project redraws or drops the wash on
## its own: this node does not list those events, so none can be forgotten.
##
## **The colours are the CIVIL ▸ Religion colours** (`CivilizationWorkspace._religion_color`), passed to the engine in
## `RELIGION_KEYS` order: no second palette. "No religion" has its own neutral tone and is a row like any other.
## A custom religion shows under its own name and colour where its nation's town leads with the faith it is based on
## (the engine sends the name and colour); what it cannot tell apart is in the README of the layer's evidence folder.
##
## Must never: show a wash for a world it was not built from, print a year it does not know, draw over pins or names.

const _MD := preload("res://shell/markdown_highlighter.gd")
const POLL_SECONDS := 0.5
## Years a run offered from the legend lasts: CIVIL ▸ Religion's own default.
const RUN_OFFER_YEARS := 50

const SHADER_CODE := """
shader_type canvas_item;
// TEXTURE is the land mask (grid sized, nearest): the wash stops at the same coast the political wash does.
uniform sampler2D lead_tex : filter_linear, repeat_disable;
uniform sampler2D second_tex : filter_linear, repeat_disable;
uniform float pitch_px = 7.0;
uniform float line_frac = 0.5;
varying vec2 local;
varying float zoom;
void vertex() {
	local = VERTEX;
	zoom = length(MODEL_MATRIX[0].xy);
}
void fragment() {
	float land = texture(TEXTURE, UV).r;
	vec4 a = texture(lead_tex, UV);
	vec4 b = texture(second_tex, UV);
	vec3 lead = a.a > 0.004 ? a.rgb / a.a : vec3(0.0);
	vec3 sec = b.a > 0.004 ? b.rgb / b.a : vec3(0.0);
	float t = (local.x + local.y) * zoom / pitch_px;
	float d = abs(fract(t) - 0.5);
	float e = max(fwidth(t), 0.001);
	float line = 1.0 - smoothstep(line_frac * 0.5 - e, line_frac * 0.5 + e, d);
	// Stripes are opaque in the second faith's colour where it counts (a strength of 1.6 times reaches full), so that they
	// read on a whole-map view and not only up close.
	float ha = clamp(b.a * 1.6, 0.0, 1.0) * line * land;
	float la = a.a * land;
	float oa = ha + la * (1.0 - ha);
	vec3 oc = oa > 0.001 ? (sec * ha + lead * la * (1.0 - ha)) / oa : vec3(0.0);
	COLOR = vec4(oc, oa);
}
"""

## Under the wash the land is drawn in muted tones, so that every colour on land is a faith: this shader reads what is
## already on screen behind it (the map's own colours and relief), takes most of the colour out and keeps the light.
## Only where the land mask says land; sea keeps its colours.
const MUTE_SHADER_CODE := """
shader_type canvas_item;
uniform sampler2D screen : hint_screen_texture, filter_linear, repeat_disable;
uniform float mute = 0.82;
uniform float lift = 0.12;
void fragment() {
	float land = texture(TEXTURE, UV).r;
	vec3 c = textureLod(screen, SCREEN_UV, 0.0).rgb;
	float g = dot(c, vec3(0.299, 0.587, 0.114));
	vec3 m = mix(c, vec3(g), mute);
	m = mix(m, vec3(0.62), lift);
	COLOR = vec4(m, land);
}
"""

## The year the layer is on (`ViewportHost.set_layer_visible("religion")`).
var shown := false
var _host: Control
var _bridge:
	get: return _host._bridge
var _view: TextureRect
var _mat: ShaderMaterial
## The muting layer under the wash (same land mask).
var _mute: TextureRect
var _legend: PanelContainer
var _legend_box: VBoxContainer
var _timer: Timer
## The engine's key of what is on screen; `""` is "nothing drawn".
var _key := ""
## The last build's answer (`state`, `legend`, ...), for the legend and the probes.
var last: Dictionary = {}
## Seconds of the last build, for the 0.3 s bar.
var last_build_ms := 0.0
## The legend's rows as `[key, share]`, for probes.
var legend_rows: Array = []


func setup(host: Control, view: TextureRect, hud_parent: Control) -> void:
	_host = host
	_view = view
	var sh := Shader.new()
	sh.code = SHADER_CODE
	_mat = ShaderMaterial.new()
	_mat.shader = sh
	_view.material = _mat
	_view.visible = false
	## The muting layer sits right under the wash, above the political washes and the provinces.
	_mute = _host._raster()
	var msh := Shader.new()
	msh.code = MUTE_SHADER_CODE
	var mm := ShaderMaterial.new()
	mm.shader = msh
	_mute.material = mm
	_mute.visible = false
	_view.get_parent().add_child(_mute)
	_view.get_parent().move_child(_mute, _view.get_index())
	_legend = PanelContainer.new()
	_legend.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_legend.visible = false
	_legend.set_anchors_preset(Control.PRESET_TOP_LEFT)
	## On the phone the top 190 px hold the title bar, the layers button and the zoom readout, so the key sits below them.
	_legend.position = Vector2(12, 200) if DccTheme.is_phone() else Vector2(12, 52)
	var box: StyleBoxFlat = _host._hud_scrim_box()
	## Nearly opaque: the key is read over every look, so its text must keep 4.5 to 1 whatever lies behind it.
	var sc := DccTheme.c("hud_scrim")
	box.bg_color = Color(sc.r, sc.g, sc.b, 0.95)
	box.content_margin_left = 10
	box.content_margin_right = 10
	box.content_margin_top = 8
	box.content_margin_bottom = 8
	_legend.add_theme_stylebox_override("panel", box)
	_legend_box = VBoxContainer.new()
	_legend_box.add_theme_constant_override("separation", 4)
	_legend_box.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_legend.add_child(_legend_box)
	hud_parent.add_child(_legend)
	_timer = Timer.new()
	_timer.wait_time = POLL_SECONDS
	_timer.timeout.connect(_poll)
	add_child(_timer)


## Turns the layer on or off. On: builds at once. Off: nothing is built and the legend goes.
func set_shown(on: bool) -> void:
	shown = on
	_view.visible = on and _key != ""
	_mute.visible = _view.visible
	_legend.visible = on
	_fade_territory()
	if on:
		refresh(true)
		_timer.start()
	else:
		_timer.stop()


## The palette the engine is given: `CivilizationWorkspace._religion_color`, in `RELIGION_KEYS` order.
func palette() -> PackedColorArray:
	var p := PackedColorArray()
	for k in CivilizationWorkspace.RELIGION_KEYS:
		p.append(CivilizationWorkspace._religion_color(String(k)))
	return p


func _poll() -> void:
	if shown and _host._engine_readable():
		refresh(false)


## Rebuilds when the engine's key moved (or `force`). Does nothing while a world is generating.
func refresh(force: bool) -> void:
	if not shown or not _host._engine_readable():
		return
	var key: String = _bridge.religion_layer_key()
	if not force and key == _key and (key != "" or not last.is_empty()):
		return
	var t0 := Time.get_ticks_usec()
	var r: Dictionary = _bridge.build_religion_layer(palette())
	last_build_ms = float(Time.get_ticks_usec() - t0) / 1000.0
	last = r
	if String(r.get("state", "")) == "ok":
		_key = String(r["key"])
		_mat.set_shader_parameter("lead_tex", r["colour"])
		_mat.set_shader_parameter("second_tex", r["second"])
		_view.texture = r["land"]
		_mute.texture = r["land"]
		_view.visible = true
		_mute.visible = true
	else:
		_key = ""
		_view.visible = false
		_mute.visible = false
		_view.texture = null
		_mute.texture = null
	if not shown:
		return
	_fade_territory()
	_build_legend()


## The political wash is paled while this one shows, so the two are never both at full strength; it comes back when this
## layer goes off. Only its opacity moves, never its visibility, so the Layers checkboxes keep telling the truth.
func _fade_territory() -> void:
	var t: CanvasItem = _host.territory_view
	t.modulate.a = 0.3 if shown and _key != "" else 1.0


## The sentence and the offer when there is nothing to draw (a run that fits is missing).
func _no_layer_text() -> String:
	match String(last.get("state", "")):
		"no_world": return "There is no world to show religions on yet."
		"no_land": return "This opened world carries no coast data, so religions cannot be placed. Generate it again."
		_: return "Religion has not been run for this world as it is now. Run it to see how religions spread."


func _build_legend() -> void:
	for c in _legend_box.get_children():
		c.queue_free()
		_legend_box.remove_child(c)
	legend_rows = []
	var title := DccTheme.mono_label("RELIGIONS", "text", DccTheme.FS_SMALL, 1)
	_legend_box.add_child(title)
	if String(last.get("state", "")) != "ok":
		var l := DccTheme.label(_no_layer_text(), "text_secondary", DccTheme.FS_SMALL)
		l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		l.custom_minimum_size.x = 220
		_legend_box.add_child(l)
		if String(last.get("state", "")) == "no_layer" or last.is_empty():
			var b := Button.new()
			b.text = "Run it (%d years)" % RUN_OFFER_YEARS
			b.mouse_filter = Control.MOUSE_FILTER_STOP
			b.pressed.connect(_run_offered)
			_legend_box.add_child(b)
		_legend.mouse_filter = Control.MOUSE_FILTER_PASS
		return
	var yrs: int = _bridge.belief_years_known()
	var sub := DccTheme.label("after %d years of spread" % yrs if yrs >= 0 else "as last run", "text_secondary", DccTheme.FS_SMALL)
	_legend_box.add_child(sub)
	for row in last.get("legend", []):
		var d: Dictionary = row
		var key := String(d["key"])
		legend_rows.append([key, float(d["share"])])
		_legend_box.add_child(_legend_row(key, float(d["share"]), String(d.get("name", "")), d.get("colour", null)))
	_legend_box.add_child(_hatch_row())


func _legend_row(key: String, share: float, name: String = "", colour = null) -> Control:
	var h := HBoxContainer.new()
	h.add_theme_constant_override("separation", 6)
	var sw := ColorRect.new()
	sw.color = colour if colour is Color else CivilizationWorkspace._religion_color(key)
	sw.custom_minimum_size = Vector2(14, 14)
	h.add_child(sw)
	var pct := "%.0f %%" % (share * 100.0) if share >= 0.005 else "<1 %"
	var l := DccTheme.label("%s  %s" % [_name_of(key, name), pct], "text_bright", DccTheme.FS_SMALL)
	h.add_child(l)
	return h


## A religion's name: a custom religion's own (the engine sends it), else the built-in label.
func _name_of(key: String, name: String) -> String:
	return name if name != "" else CivilizationWorkspace._religion_label(key)


## The lowest contrast between a legend text and the key's own background, for the probe: 4.5 is the bar.
func legend_contrast() -> float:
	var bg: Color = (_legend.get_theme_stylebox("panel") as StyleBoxFlat).bg_color
	bg.a = 1.0
	var lo := 99.0
	var stack: Array = [_legend_box]
	while not stack.is_empty():
		var n: Node = stack.pop_back()
		for c in n.get_children():
			stack.append(c)
		if n is Label:
			lo = minf(lo, _MD.contrast((n as Label).get_theme_color("font_color"), bg))
	return lo


## The legend's line about the hatch, with a small striped swatch drawn by the same rule.
func _hatch_row() -> Control:
	var h := HBoxContainer.new()
	h.add_theme_constant_override("separation", 6)
	var sw := Control.new()
	sw.custom_minimum_size = Vector2(14, 14)
	sw.clip_contents = true
	sw.draw.connect(func() -> void:
		sw.draw_rect(Rect2(Vector2.ZERO, Vector2(14, 14)), Color(0.5, 0.5, 0.5, 0.35))
		for i in range(-14, 15, 5):
			sw.draw_line(Vector2(i, 14), Vector2(i + 14, 0), Color(0.9, 0.9, 0.9, 0.95), 1.5))
	h.add_child(sw)
	var l := DccTheme.label("Stripes: a mixed land, in the second religion", "text_secondary", DccTheme.FS_SMALL)
	h.add_child(l)
	return h


## The legend's offer: the very run CIVIL ▸ Religion has (its workspace does it and refreshes the pins).
func _run_offered() -> void:
	var win = null
	var n: Node = _host
	while n != null and win == null:
		win = n.get("faction_roster_window")
		n = n.get_parent()
	if win != null and win.has_signal("belief_run_requested"):
		win.belief_run_requested.emit()
	else:
		_bridge.civ_belief_run(RUN_OFFER_YEARS)
	refresh(true)


## What the layer says at grid position (`gx`, `gy`) as a short line for the cursor readout, or `""` when the layer is off,
## has nothing, or the point is water or unsettled: `The Revealed Law 72 % · Sun cult 21 %`.
func readout(gx: float, gy: float) -> String:
	if not shown or _key == "":
		return ""
	var r: Dictionary = _bridge.religion_at(gx, gy)
	if String(r.get("state", "")) != "ok" or not bool(r.get("covered", false)):
		return ""
	var parts: PackedStringArray = []
	for row in r.get("shares", []):
		var d: Dictionary = row
		var s := float(d["share"])
		if parts.size() >= 3 or (parts.size() >= 1 and s < 0.05):
			break
		parts.append("%s %.0f %%" % [_name_of(String(d["key"]), String(d.get("name", ""))), s * 100.0])
	return "  ·  ".join(parts)
