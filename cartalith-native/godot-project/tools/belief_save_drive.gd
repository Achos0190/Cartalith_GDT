extends RefCounted
## Ruling EA item 1 (2026-11-01, built 2026-12-07): the belief layer is saved with the world, driven through the REAL
## shell (`TOOLING_PLAN.md` TP-2). Run:
##   python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop res://tools/belief_save_drive.gd \
##       --dll DLL --out DIR --root C:/cw/<own scratch>
## Steps: (1) past the welcome card with a real click; (2) generate seed 483920 at 512 x 328 (the shell's own
## `EngineBridge.generate`); (3) run 200 years of belief diffusion (`civ_belief_run`, the CIVIL > Religion Run's call)
## and the landmark pass (`landmark_run`, which counts pilgrimage sites' towns by that layer, Ruling IW Q7); record
## every settlement's `religion` / `adherents` and the pilgrimage sites; (4) save the project to the run's out dir
## (`EngineBridge.save_project`, File > Save's call) and confirm the archive carries `entities/belief.json`;
## (5) generate another world (so nothing is left in memory), then reopen the save through `DccApp.open_project_busy`
## (File > Open's path, warmed under the busy overlay); (6) the layer is back: `civ_belief_run(0)` reports it current
## (no re-seed), every settlement's `religion` / `adherents` equal step 3's, CIVIL > Religion draws; capture;
## (7) re-run the landmark pass on the reopened world: the same pilgrimage sites.
## Every check prints `ok` or `FAIL`; the launcher exits 1 on any FAIL.
## Mutant: build the dll with `civ_from_project`'s `belief_from_data(...)` replaced by `Vec::new()`; step 6 goes red.
## Writes only inside the scratch user data dir; the launcher runs with an empty scratch APPDATA.

const SEED := 483920
var _fails := 0
var app: Node
var bridge


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _find(ctx, t: String, cls: String = "") -> Dictionary:
	for e in DriveCtx.dump_ui(ctx, t):
		if cls == "" or e["class"] == cls:
			return e
	return {}


func _wait_for(ctx, t: String, secs: float = 20.0, cls: String = "") -> Dictionary:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		var e := _find(ctx, t, cls)
		if not e.is_empty():
			return e
		await ctx.wait(0.25)
	return {}


func _click_entry(ctx, e: Dictionary) -> void:
	var r: Array = e["rect"]
	await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))


func _generate(ctx, seed_v: int) -> void:
	bridge.generate({"seed": seed_v, "width_km": 800.0, "grid_w": 512, "grid_h": 328, "archetype": "", "villages": true, "sea_level": 0.45})
	var t0 := Time.get_ticks_msec()
	await ctx.wait(0.2)
	while bool(bridge.generating) and Time.get_ticks_msec() - t0 < 300000:
		await ctx.wait(0.25)
	await ctx.wait(2.0)


## Every settlement's belief keys as one comparable text: `tid`, `religion` and the `adherents` map, or a marker when
## the keys are absent (no layer). JSON text, so two snapshots compare exactly.
func _belief_snapshot() -> Array:
	var out: Array = []
	for p in bridge.settlements():
		var d: Dictionary = p
		out.append("%s|%s|%s" % [str(d.get("tid", "?")), str(d.get("religion", "<none>")), JSON.stringify(d.get("adherents", {}), "", true)])
	return out


## The pilgrimage sites the last landmark pass placed, as sorted comparable text.
func _pilgrim_sites() -> Array:
	var out: Array = []
	for lm in bridge.landmarks():
		var d: Dictionary = lm
		if String(d.get("kind", "")) == "pilgrimage_site":
			out.append(JSON.stringify(d, "", true))
	out.sort()
	return out


func run(ctx) -> void:
	app = ctx.get_scene_root()
	if not app.has_method("open_project_busy"):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	var cont := await _wait_for(ctx, "Continue without a world")
	_check(ctx, "welcome card shows Continue", not cont.is_empty())
	if not cont.is_empty():
		await _click_entry(ctx, cont)
	await ctx.wait(0.5)

	# (2) a world
	await _generate(ctx, SEED)
	var n: int = bridge.settlements().size()
	_check(ctx, "a world with settlements", n > 1, str(n))
	var none_before := _belief_snapshot()
	_check(ctx, "positive control: before any run no settlement carries a religion key",
		none_before.all(func(s): return String(s).contains("|<none>|")))

	# (3) a belief run, then the landmark pass that reads it
	var r: Dictionary = bridge.civ_belief_run(200)
	ctx.log("belief run: %s" % str(r))
	_check(ctx, "the run seeded a layer with a faith in it", bool(r.get("seeded", false)) and bool(r.get("any_faith", false)), str(r))
	var before := _belief_snapshot()
	_check(ctx, "every settlement now carries a religion key", not before.any(func(s): return String(s).contains("|<none>|")))
	var lm1: Dictionary = await bridge.landmark_run()
	_check(ctx, "landmark pass ran", bool(lm1.get("ok", false)), str(lm1.get("error", "")))
	var sites1 := _pilgrim_sites()
	ctx.log("pilgrimage sites before save: %d" % sites1.size())
	for s in sites1:
		ctx.log("  " + String(s))
	await ctx.capture("before_save")

	# (4) save
	# The user data dir lies under the launcher's scratch APPDATA, never the owner's.
	var path: String = OS.get_user_data_dir().path_join("belief_save.ctl")
	_check(ctx, "the save path is under the scratch root", path.replace("\\", "/").to_lower().begins_with("c:/cw/"), path)
	if _fails > 0:
		return
	var saved: bool = bridge.save_project(path)
	_check(ctx, "File > Save's call wrote the project", saved, path)
	var zr := ZIPReader.new()
	var has_slot := zr.open(path) == OK and zr.get_files().has("entities/belief.json")
	zr.close()
	_check(ctx, "the archive carries entities/belief.json", has_slot)

	# (5) another world, then reopen
	await _generate(ctx, SEED + 1)
	_check(ctx, "positive control: the other world has no belief layer",
		_belief_snapshot().all(func(s): return String(s).contains("|<none>|")))
	var opened: bool = await app.open_project_busy(path)
	await ctx.wait(2.0)
	_check(ctx, "File > Open's path reopened the save", opened)

	# (6) the layer is back
	var after := _belief_snapshot()
	_check(ctx, "the same settlements came back", after.size() == before.size(), "%d vs %d" % [after.size(), before.size()])
	var same := after.size() == before.size()
	var first_diff := ""
	for i in range(mini(after.size(), before.size())):
		if after[i] != before[i]:
			same = false
			first_diff = "%s  vs  %s" % [before[i], after[i]]
			break
	_check(ctx, "every settlement's religion and adherents equal the saved run's", same, first_diff)
	var r0: Dictionary = bridge.civ_belief_run(0)
	_check(ctx, "the reopened layer is current (a zero-year run does not re-seed)", not bool(r0.get("seeded", true)), str(r0))
	app.select_domain("civilization")
	await ctx.wait(1.5)
	# CIVIL's Religion row reads "N faiths" only from a live layer (`civilization_workspace.gd::_religion_state`).
	var faiths := await _wait_for(ctx, "faiths", 5.0)
	_check(ctx, "CIVIL > Religion counts faiths on the reopened world", not faiths.is_empty())
	var rel := _find(ctx, "Religion", "Button")
	if rel.is_empty():
		rel = _find(ctx, "Religion")
	if not rel.is_empty():
		await _click_entry(ctx, rel)
		await ctx.wait(1.5)
	await ctx.capture("after_reopen_civil", 4000)

	# (7) the landmark pass on the reopened world
	var lm2: Dictionary = await bridge.landmark_run()
	_check(ctx, "landmark pass ran on the reopened world", bool(lm2.get("ok", false)), str(lm2.get("error", "")))
	var sites2 := _pilgrim_sites()
	ctx.log("pilgrimage sites after reopen: %d" % sites2.size())
	_check(ctx, "the same pilgrimage sites", sites2 == sites1, "%d vs %d" % [sites1.size(), sites2.size()])
	await ctx.capture("after_reopen_landmarks")
	ctx.log("checks failed: %d" % _fails)
