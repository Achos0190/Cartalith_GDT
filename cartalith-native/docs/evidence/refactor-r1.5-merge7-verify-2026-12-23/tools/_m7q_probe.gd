extends "res://_shellmerge_probe.gd"
## The checker's closer look at the list through changes of form: entry, ring and free map after every step.
func drift() -> void:
	await _waiting()
	var home := _vp.size
	await _press(_hits()[20], "a row far down")
	print("M7Q start ", rd._waiting_top(), " free ", _ring_free(), " ", home)
	for round_ in 3:
		for s in [Vector2i(393, 852), Vector2i(852, 393), Vector2i(1280, 800), home]:
			_vp.size = s; get_tree().root.size_changed.emit()
			await get_tree().create_timer(3.0).timeout
			print("M7Q ", s, " top ", rd._waiting_top(), " free ", _ring_free(), " held ", rd._waiting_held)
	rd.close_waiting_list()
