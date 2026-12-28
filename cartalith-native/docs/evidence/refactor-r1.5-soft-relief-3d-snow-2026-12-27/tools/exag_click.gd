extends Node
## Scratch: opens the Relief exaggeration submenu and presses its rows with real mouse events.
func _frames(n: int) -> void:
	for _i in n:
		await get_tree().process_frame

func _find(n: Node) -> PopupMenu:
	if n is PopupMenu and n.name == "ReliefExag":
		return n
	for c in n.get_children(true):
		var r := _find(c)
		if r != null:
			return r
	return null

## Presses the row through the app's own input path, at the pointer height where the popup says that row is focused.
func _ev(p: PopupMenu, e: InputEventMouse, at: Vector2) -> void:
	e.window_id = 0 if p.is_embedded() else p.get_window_id()
	e.position = at + (Vector2(p.position) if p.is_embedded() else Vector2.ZERO)
	e.global_position = e.position
	Input.parse_input_event(e)
	Input.flush_buffered_events()
	await get_tree().process_frame
	await get_tree().process_frame

func _press(p: PopupMenu, row: int) -> bool:
	for y in range(4, p.size.y, 4):
		var m := InputEventMouseMotion.new()
		m.relative = Vector2(0, 4)
		await _ev(p, m, Vector2(p.size.x * 0.4, y))
		if p.get_focused_item() == row:
			for down in [true, false]:
				var b := InputEventMouseButton.new()
				b.button_index = MOUSE_BUTTON_LEFT
				b.button_mask = MOUSE_BUTTON_MASK_LEFT if down else 0
				b.pressed = down
				await _ev(p, b, Vector2(p.size.x * 0.4, y))
			return true
	print("CLICK never focused; embedded ", p.is_embedded(), " size ", p.size, " visible ", p.visible)
	return false

func _ready() -> void:
	var app: Node = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await get_tree().create_timer(2.0).timeout
	var p := _find(app)
	print("CLICK popup found ", p != null)
	if p == null:
		get_tree().quit(2)
		return
	var bad := 0
	for step in [["rung", 1], ["standard", p.item_count - 1]]:
		p.popup(Rect2i(300, 200, 10, 10))
		await get_tree().create_timer(0.6).timeout
		var row: int = step[1]
		var txt := p.get_item_text(row)
		var tip := p.get_item_tooltip(row)
		var hit: bool = await _press(p, row)
		await _frames(6)
		var has := DccSettings.has_relief_exaggeration_default()
		var want: bool = step[0] == "rung"
		if not hit or has != want:
			bad += 1
		print("CLICK %s row %d '%s' tip '%s' pressed %s stored %s value %.2f checked %s" % [step[0], row, txt, tip, hit, has, DccSettings.relief_exaggeration_default(), p.is_item_checked(row)])
	print("CLICK RESULT fail=%d" % bad)
	get_tree().quit(1 if bad else 0)
