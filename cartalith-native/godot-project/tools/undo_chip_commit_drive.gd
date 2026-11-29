extends RefCounted
## Protects the phone's Way Commit from the floating undo chip (OUTSTANDING_WORK row "Phone, seen 2026-11-29", frame
## `r1_draft_after_same_world_25406.png`: after a fjord carve the chip `PhoneUndoChip` drew over the strip's Commit pill).
## `DccShell._place_phone_undo_chip` lifts the chip above the armed-tool strip. Real input: the Way tool is armed, two
## map points are CLICKED, a fjord carve makes an undo step (the chip shows), then Commit is CLICKED and must commit.
##   fennara_drive.py GODOT --shell desktop|tablet|phone res://tools/undo_chip_commit_drive.gd --dll DLL --out DIR --root ROOT
## Desktop and tablet build no chip; the same steps there show their Commit still commits.
## Mutant: `undo_chip_commit_mutant.py lift` (the chip's lift off, back on the strip): the phone run goes red.
var _fails := 0

## Phone canvas spots on the open map (450x975), the ones `draft_world_change_drive.gd` measured on its 2026-11-29 frame.
const PHONE_SPOTS := [Vector2(120, 300), Vector2(320, 300)]

func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])

func _infra(app) -> Object:
	for ws in app._workspaces:
		var i = ws.get("_infra") if ws != null else null
		if i != null and is_instance_valid(i):
			return i
	return null

## True when `c` is `target` or inside it (a button's label child picks as the button).
func _within(c: Node, target: Node) -> bool:
	while c != null:
		if c == target:
			return true
		c = c.get_parent()
	return false

func run(ctx) -> void:
	var root: Node = ctx.get_scene_root()
	var app: Node = root if root.has_method("select_domain") else root.find_child("App", true, false)
	var bridge = app.bridge
	var size: Vector2 = root.get_viewport().get_visible_rect().size
	var phone := size.x < 700.0
	ctx.log("form: canvas %s %s" % [str(size), "phone" if phone else "desktop/tablet"])
	var start := {}
	for t in ["Continue without a world", "+ NEW WORLD"]:
		for e in DriveCtx.dump_ui(ctx, t):
			start = e
		if not start.is_empty():
			break
	if not start.is_empty():
		await DriveCtx.click(ctx, Vector2(start["rect"][0] + start["rect"][2] / 2.0, start["rect"][1] + start["rect"][3] / 2.0))
		if phone:
			for e in DriveCtx.dump_ui(ctx, "CANCEL"):
				await DriveCtx.click(ctx, Vector2(e["rect"][0] + e["rect"][2] / 2.0, e["rect"][1] + e["rect"][3] / 2.0))
	await ctx.wait(1.0)
	bridge.generate({"seed": 24601, "width_km": 800.0, "grid_w": 512, "grid_h": 328, "archetype": "", "villages": true, "sea_level": 0.45})
	var t0 := Time.get_ticks_msec()
	await ctx.wait(0.5)
	while (bool(bridge.generating) or bridge.settlements().size() == 0) and Time.get_ticks_msec() - t0 < 300000:
		await ctx.wait(0.5)
	await ctx.wait(3.0)
	app.select_domain("civilization")
	await ctx.wait(1.0)
	var infra := _infra(app)
	_check(ctx, "the infrastructure workspace is reachable", infra != null)
	app.arm_tool("way")
	await ctx.wait(1.0)
	app.viewport.reset_view()
	await ctx.wait(0.5)
	var ss: Array = bridge.settlements()
	## Desktop/tablet: two settlements inland and 40+ cells apart (the click snaps to a place or way).
	var picks: Array = [0]
	for i in ss.size():
		var x := float(ss[i]["x"])
		var y := float(ss[i]["y"])
		if picks.size() < 2 and x > 40.0 and y > 40.0 and x < 470.0 and y < 290.0 \
				and Vector2(x, y).distance_to(Vector2(ss[0]["x"], ss[0]["y"])) > 40.0:
			picks.append(i)
	for k in 2:
		var p: Vector2 = PHONE_SPOTS[k] if phone else app.viewport.global_position + app.viewport.grid_to_view(float(ss[picks[k]]["x"]), float(ss[picks[k]]["y"]))
		await DriveCtx.click(ctx, p)
		await ctx.wait(0.4)
	_check(ctx, "two real clicks made a two-point draft", (infra.get("_way_points") as PackedVector2Array).size() == 2,
		str((infra.get("_way_points") as PackedVector2Array).size()))
	var f: Dictionary = bridge.carve_fjords()
	await ctx.wait(2.0)
	_check(ctx, "positive control: the fjord carve answered ok and left an undo step", bool(f.get("ok", false)) and bool(app.can_undo_any()), str(f))
	await ctx.wait(1.0)
	## The Commit a finger reaches: the phone's strip pill, or the first visible enabled "✓ Commit" (the Way options row,
	## `infrastructure_workspace.gd`) on desktop and tablet.
	var commit: Control = null
	if phone:
		commit = app._tool_strip.get("_commit")
	else:
		for e in DriveCtx.dump_ui(ctx, "Commit"):
			var n: Node = root.get_node_or_null(NodePath(String(e["path"])))
			if n is Button and String((n as Button).text).ends_with("Commit") and bool(e["enabled"]):
				commit = n
				break
	_check(ctx, "a visible enabled Commit exists", commit != null and commit.is_visible_in_tree() and not (commit as Button).disabled)
	if commit == null:
		ctx.log("UNDO CHIP COMMIT FAIL: %d check(s)" % _fails)
		return
	var cr: Rect2 = DriveCtx.rect_of(commit)
	ctx.log("commit rect %s" % str(cr))
	if phone:
		var chip: Control = app._phone_undo_chip
		var ur: Rect2 = DriveCtx.rect_of(chip)
		ctx.log("undo chip rect %s visible=%s" % [str(ur), str(chip.is_visible_in_tree())])
		_check(ctx, "positive control: the undo chip shows after the carve", chip.is_visible_in_tree())
		_check(ctx, "the undo chip does not overlap Commit", not ur.intersects(cr), "chip %s commit %s" % [str(ur), str(cr)])
		## 44 dp touch floor at the phone form's density (`fennara_drive.py` phone: 1.094) = 48.1 px.
		_check(ctx, "Commit is at least 44 dp tall (48 px at 1.094)", cr.size.y >= 48.0, str(cr.size))
		var strip_r: Rect2 = DriveCtx.rect_of(app._tool_strip)
		_check(ctx, "the undo chip sits above the tool strip", ur.end.y <= strip_r.position.y + 0.5, "chip %s strip %s" % [str(ur), str(strip_r)])
	var mid := cr.get_center()
	DriveCtx._motion(ctx, mid)
	await DriveCtx._frames(ctx, 3)
	var hov: Control = root.get_viewport().gui_get_hovered_control()
	_check(ctx, "the control under Commit's centre is Commit", _within(hov, commit), str(hov.get_path()) if hov != null else "none")
	await ctx.capture("before_commit")
	var roads0: int = bridge.roads().size()
	await DriveCtx.click(ctx, mid)
	await ctx.wait(1.5)
	var roads1: int = bridge.roads().size()
	_check(ctx, "tapping Commit committed the way (draft emptied, one more road)",
		(infra.get("_way_points") as PackedVector2Array).size() == 0 and roads1 == roads0 + 1,
		"points=%d roads %d -> %d" % [(infra.get("_way_points") as PackedVector2Array).size(), roads0, roads1])
	await ctx.capture("after_commit")
	if phone:
		## Coordinator evidence 2026-11-29 (`ifpin_final2` frame `phone_32_renamed_on_map.png`): the chip also covered the
		## Label tool's leading LABEL pill. Every armed tool's strip leads with that pill (`ToolFan.mount` into row 1).
		for tool in ["way", "label"]:
			app.arm_tool(tool)
			await ctx.wait(1.0)
			await _lead_pill_clear(ctx, app, root, tool)
		await ctx.capture("label_armed")
	ctx.log("UNDO CHIP COMMIT %s" % ("FAIL: %d check(s)" % _fails if _fails > 0 else "PASS"))

## Phone: the armed tool's leading pill (row 1's first child) is clear of the undo chip and is what a finger at its
## centre reaches. The chip must be showing, or the check proves nothing.
func _lead_pill_clear(ctx, app, root: Node, tool: String) -> void:
	var chip: Control = app._phone_undo_chip
	var row1: Control = app._tool_strip.get("_row1")
	var pill: Control = row1.get_child(0) if row1 != null and row1.get_child_count() > 0 else null
	_check(ctx, "%s: positive control: the undo chip shows and the strip leads with a pill" % tool,
		chip.is_visible_in_tree() and pill != null and pill.is_visible_in_tree())
	if pill == null:
		return
	var pr: Rect2 = DriveCtx.rect_of(pill)
	var ur: Rect2 = DriveCtx.rect_of(chip)
	_check(ctx, "%s: the undo chip does not overlap the leading pill" % tool, not ur.intersects(pr), "chip %s pill %s" % [str(ur), str(pr)])
	DriveCtx._motion(ctx, pr.get_center())
	await DriveCtx._frames(ctx, 3)
	var hov: Control = root.get_viewport().gui_get_hovered_control()
	_check(ctx, "%s: the control under the leading pill's centre is the pill" % tool, _within(hov, pill), str(hov.get_path()) if hov != null else "none")
