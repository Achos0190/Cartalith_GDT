extends Node

## **Keeps the title bar's x alive while a dialog is open** (Ruling LC item 28's follow-up, 2026-12-23). One node for every
## dialog of the shell, the ones built later included; no dialog has to know about it.
##
## The fault: Godot drops the operating system's close request while the main window has an exclusive child
## (`Window::_event_callback`, `WINDOW_EVENT_CLOSE_REQUEST`), and every `AcceptDialog` is exclusive by default. With the
## welcome screen or any other dialog open, the x and Alt+F4 did nothing and no code of ours ran.
##
## What it does: a dialog that lies straight over the shell gets `transient = false` while it shows. Godot then does not hold it
## as the main window's exclusive child, so the close arrives at `DccShell._close_requested`. The dialog stays `exclusive`,
## which `DccWidgets.stack_host`, `menus.gd` and `AcceptDialog` itself read. What Godot did besides, keeping mouse, touch and
## keys from what lies behind the dialog, `_input` does here.
##
## Not `exclusive = false`: that lets an `AcceptDialog` be treated as a plain window, and every place that asks for `exclusive`
## would have to learn a second word for it. Not signals: `popup_centered` on a window that is already open (the cards do it
## to fit their height) sets `transient` again and tells nobody. So the few open windows are looked at every frame.
##
## Must never: touch a dialog that lies over another open dialog (that one does not stop the main window's close), or a native
## window (`PopoutHost`; not in the list read here), whose `transient` is what keeps it above the app.

## The dialogs that are open with `transient` taken away. They get it back when they close, because the same window may be
## shown over another dialog next time (`DccWidgets.reparent_over`).
var _taken: Array[Window] = []


## Runs after every other `_process`, so a dialog opened in this frame is seen in this frame.
func _ready() -> void:
	name = "ModalGate"
	process_priority = 1000


func _process(_delta: float) -> void:
	for w in get_viewport().get_embedded_subwindows():
		if w.visible and w.exclusive and w.transient and _over_shell(w):
			w.transient = false
			if not _taken.has(w):
				_taken.append(w)
				## Last in the shell, so this `_input` runs before every other one in it (the busy overlay does the same).
				get_parent().move_child(self, -1)
	for i in range(_taken.size() - 1, -1, -1):
		if not is_instance_valid(_taken[i]):
			_taken.remove_at(i)
		elif not _taken[i].visible or _taken[i].transient:
			_taken[i].transient = true
			_taken.remove_at(i)


## True when no other open window lies between `w` and the main window. A hidden one does not count: Godot would make `w` its
## child all the same, and then nothing kept the shell from the clicks beside `w`.
func _over_shell(w: Window) -> bool:
	var n := w.get_parent()
	while n != null and not (n is Window and (n as Window).visible):
		n = n.get_parent()
	return n == get_tree().root


## Embedded windows get their events before any `_input`, so what arrives here was meant for the shell behind the dialog.
## A press beside it takes the keyboard from the dialog, which Godot gave back to an exclusive child; without it Esc, Tab and
## Enter do nothing any more. So the one on top gets it again.
func _input(event: InputEvent) -> void:
	for w in _taken:
		if is_instance_valid(w) and w.visible and w.exclusive:
			get_viewport().set_input_as_handled()
			if (event is InputEventMouseButton or event is InputEventScreenTouch) and event.is_pressed():
				var open := get_viewport().get_embedded_subwindows().filter(func(q): return q.visible)
				open[-1].grab_focus.call_deferred()
			return
