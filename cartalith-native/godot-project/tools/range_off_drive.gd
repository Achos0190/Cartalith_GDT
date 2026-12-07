extends "res://tools/line_labels_drive.gd"
## Ruling JI (2026-12-07): the switch-off proof and the label pass's cost for mountain range names. `line_labels_drive.gd`
## (seed 4242, 1024 x 640, 1 200 km; x1, x4, x16; ON and OFF arms with a DIGEST line each), with one change: each arm
## RE-RUNS the labelling pass after writing the switch (`CartographyWorkspace._regenerate_labels`), so the OFF arm's
## labels are what a world with the switch off generates (no range rows; a ridge keeps its "Ridge"), not the ON run's
## rows drawn with line labels off. Run once on the shell and dll before the change and once after: every OFF digest
## must be equal. Also logs, per arm, `GENCOST <arm> labels_generate median <ms> (<min>..<max>)` over five runs (the
## engine's whole labelling pass, ranges included when on), and `RANGES <arm> <n>` (range rows with a line).
## Run: python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|phone res://tools/range_off_drive.gd
##        --dll DLL --out DIR   (env LL_TAG, LL_SHOTS, LL_SEED, LL_GRID, LL_KM as line_labels_drive.gd)


func _set_arm(ctx, on: bool) -> void:
	_app.bridge.param_set("labels_follow_lines", on)
	for w in _app._workspaces:
		if (w as Object).get_script().get_global_name() == "CartographyWorkspace":
			w._regenerate_labels()
	await ctx.wait(1.0)
	await super._set_arm(ctx, on)
	var ts: Array = []
	for _k in 5:
		ts.append(float(_app.bridge.labels_generate({}).get("elapsed_ms", -1)))
	ts.sort()
	var arm := "ON" if on else "OFF"
	ctx.log("GENCOST %s labels_generate median %.0f ms (%.0f..%.0f)" % [arm, ts[2], ts[0], ts[4]])
	var n := 0
	if _app.bridge.has_method("follow_label_lines"):
		for r: Dictionary in _app.bridge.follow_label_lines():
			if String(r.get("kind", "")) == "range":
				n += 1
	ctx.log("RANGES %s %d" % [arm, n])
