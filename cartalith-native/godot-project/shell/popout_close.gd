extends Node

## **The x of a pop-out whose own question is open counts as that question's Cancel; the window stays, and a second x closes it**
## (Ruling LC item 43, 2026-12-23). Alt+F4 there is the same request. Added by `PopoutHost` to every native window.
##
## Godot drops that close and tells nobody, so the library holds it back instead while a question is open (`PopoutClose.hold`,
## `popout_close.rs`, which says why it cannot be done here) and this node presses the question's own Cancel button.
##
## Must never: give a question any other answer. One without a Cancel stays open, and so does any while a run is on (`BusyOverlay` takes
## the pop-out's input, so no button of it answers then either): the x does nothing, as before. Must not hold a window without a question.

## The library's half, or null with one that has no `PopoutClose`; the x then stays dropped, as Godot has it.
var _library: RefCounted = ClassDB.instantiate(&"PopoutClose") if ClassDB.class_exists(&"PopoutClose") else null
var _held := false


func _process(_delta: float) -> void:
	var host := get_parent() as Window
	if _library == null or host == null or not host.visible or host.is_embedded():
		_held = false   ## a hidden pop-out has no window; the next one it gets is a new one
		return
	var question := _question(host)
	if question == null and not _held:
		return
	_held = question != null
	var hwnd := DisplayServer.window_get_native_handle(DisplayServer.WINDOW_HANDLE, host.get_window_id())
	if _library.hold(hwnd, _held) and question != null and not host.gui_disable_input:
		var cancel := DccWidgets.cancel_button(question)
		if cancel != null:
			cancel.pressed.emit()


## The innermost open question over `host`: one in a window of its own (`PopoutHost.present`), else the topmost one drawn in it.
func _question(host: Window) -> Window:
	for w in PopoutHost.native_windows(get_tree()):
		if w.exclusive and host.is_ancestor_of(w):
			return w
	var inside := host.get_embedded_subwindows()
	for i in range(inside.size() - 1, -1, -1):
		if inside[i].visible and inside[i].exclusive:
			return inside[i]
	return null
