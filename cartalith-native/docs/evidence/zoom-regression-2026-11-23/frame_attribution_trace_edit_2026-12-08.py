import sys
root=sys.argv[1]
def edit(rel, pairs, append=''):
    p=root+'/'+rel; s=open(p,encoding='utf-8').read()
    for a,b in pairs:
        assert s.count(a)==1,(rel,a); s=s.replace(a,b)
    open(p,'w',encoding='utf-8',newline='\n').write(s.rstrip('\n')+'\n'+append)
edit('_zoomcost_probe.gd',[
("""func _frame() -> Dictionary:
	await RenderingServer.frame_post_draw
	var now := Time.get_ticks_usec()""","""var _tr_notch := 0
var _tr_pf := 0
func _tr_on_pf() -> void:
	_tr_pf = Time.get_ticks_usec()
func _frame() -> Dictionary:
	await RenderingServer.frame_post_draw
	var now := Time.get_ticks_usec()
	var vrid := get_viewport().get_viewport_rid()
	var ov = _vh.overlay
	var P := Performance
	print("TR f=%d notch=%d ms=%.2f pre=%.2f proc=%.2f phys=%.2f post=%.2f rcpu=%.2f rgpu=%.2f ovd=%.2f lyd=%.2f lyn=%d objs=%d nodes=%d orph=%d calls=%d prims=%d texmb=%.1f vmb=%.1f lodpend=%d ovpend=%d" % [
		Engine.get_frames_drawn(), _tr_notch, (now - _last_us) / 1000.0, (_tr_pf - _last_us) / 1000.0,
		P.get_monitor(P.TIME_PROCESS) * 1000.0, P.get_monitor(P.TIME_PHYSICS_PROCESS) * 1000.0, (now - _tr_pf) / 1000.0,
		RenderingServer.viewport_get_measured_render_time_cpu(vrid), RenderingServer.viewport_get_measured_render_time_gpu(vrid),
		ov._tr_ovd / 1000.0, ov._tr_lyd / 1000.0, ov._tr_lyn,
		P.get_monitor(P.OBJECT_COUNT), P.get_monitor(P.OBJECT_NODE_COUNT), P.get_monitor(P.OBJECT_ORPHAN_NODE_COUNT),
		P.get_monitor(P.RENDER_TOTAL_DRAW_CALLS_IN_FRAME), P.get_monitor(P.RENDER_TOTAL_PRIMITIVES_IN_FRAME),
		P.get_monitor(P.RENDER_TEXTURE_MEM_USED) / 1048576.0, P.get_monitor(P.RENDER_VIDEO_MEM_USED) / 1048576.0,
		_vh.lod_pending(), _ov_pending()])
	ov._tr_ovd = 0; ov._tr_lyd = 0; ov._tr_lyn = 0"""),
("""	_vh.reset_view()
	for k in 10:
		await _frame()
	var out := {""","""	RenderingServer.viewport_set_measure_render_time(get_viewport().get_viewport_rid(), true)
	get_tree().process_frame.connect(_tr_on_pf)
	_vh.reset_view()
	for k in 10:
		await _frame()
	var out := {"""),
("""	for k in 10:
		_vh.overlay.queue_redraw()""","""	_tr_notch = -2
	for k in 10:
		_vh.overlay.queue_redraw()"""),
("""	for n in _notches:
		var t0 := Time.get_ticks_usec()""","""	for n in _notches:
		_tr_notch = n + 1
		var t0 := Time.get_ticks_usec()"""),
("""	out["notches"] = notches""","""	_tr_notch = -1
	out["notches"] = notches"""),
])
edit('map_overlay.gd',[
("""func _draw() -> void:
	var rect := _displayed_rect()""","""var _tr_ovd := 0
var _tr_lyd := 0
var _tr_lyn := 0
func _draw() -> void:
	var t := Time.get_ticks_usec()
	_draw_inner()
	_tr_ovd += Time.get_ticks_usec() - t

func _draw_inner() -> void:
	var rect := _displayed_rect()"""),
("""	func _draw() -> void:
		if slot < 0:
			ov._draw_dyn(self)
		else:
			ov._draw_chunk(self)""","""	func _draw() -> void:
		var t := Time.get_ticks_usec()
		if slot < 0:
			ov._draw_dyn(self)
		else:
			ov._draw_chunk(self)
		ov._tr_lyd += Time.get_ticks_usec() - t
		ov._tr_lyn += 1"""),
])
print('edited')
