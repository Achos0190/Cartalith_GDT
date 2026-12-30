extends Node
## Mutation-testing gap in `WorldGen::lod_cache_key` (`cartalith-godot/src/lib.rs`,
## grep `fn lod_cache_key`): the line folding in
## `self.params.passes.glacial_snowline.to_bits()` survived a mutation to
## `-> 0u64`. The line's own doc comment states why it is needed: three of
## LOD-D4's four new cache inputs (`peak_m`, `lapse_rate`, `planet.g`) also
## bump a pipeline-stage version through `params::invalidates`, so they would
## usually be caught twice over; `passes.glacial_snowline` does NOT
## (`params::invalidates("passes.glacial_snowline")` is `None` -- confirmed by
## reading `params.rs` for this probe), so without the explicit term a
## snowline change is invisible to the key and `WorldGen::lod_snapshot()`
## reuses a `TileFields` snapshot built at the OLD snowline.
##
## Because `lod_synthesize_tile` (the `#[func]` this probe drives) goes
## through exactly that cache (`lod_snapshot() -> lod_worker.snapshot_for
## (&key)`), the mutant is reachable from here even though `lod_cache_key` is
## a private method on a cdylib `GodotClass` (`MISTAKES.md`'s row 32/48).
##
## # Which worlds read the setting (2026-12-29)
##
## Since Ruling JQ item 4 (2026-12-07) the ice of a new world is drawn above its latitude's own ice line
## (`glacier_ela_draw`, on in the shipped app), and `glacial_snowline` is read only where that switch is off: in every world
## saved before it. This probe never switched it off, so from that day its section 3 moved a setting nothing read and stood red.
## It now builds such an older world, and checks that the switch is off. Section 3b is today's default: the switch itself is in
## the key, and the setting then moves no pixel.
##
## # What this probe finds about the "ice off" case (task step 3)
##
## **Fixed 2026-09-21.** `lod_cache_key`'s `glacial_snowline` term used to
## fold in unconditionally -- it did not check `appearance.ice_strength` at
## all -- while the RENDER path (`render.rs`, both `glacier_on`/`cryo` call
## sites, grepped) gates BOTH the glacier field and the cryo lapse
## correction on `ice_strength > 0.0`. With ice off, changing the snowline
## still busted the cache (a fresh `TileFields` was built every time) even
## though the pixels it produces are structurally guaranteed to be
## identical, because the render path never reads `tf.glacier`/`tf.cryo`
## when `ice_strength <= 0.0`. That was an over-invalidation (wasted
## ~480 ms rebuild), not a correctness bug. The key now folds in the term
## only when `ice_strength > 0.0`, and folds in a constant otherwise.
##
## Section 4 below asserts BOTH the PIXEL claim (byte-identical -- unchanged
## by the fix, since the fix cannot change what was already correct output)
## AND, new in this pass, that the cache was NOT invalidated: `lod_worker
## ::LodWorker::generation` (exposed as `lod_worker_stats()["generation"]`)
## is bumped only by an actual snapshot rebuild (`install`/`prepare`
## deciding to build), never by a cache hit, so reading it before and after
## is the "rebuilt but happened to match" vs. "not rebuilt at all"
## distinction `MISTAKES.md`'s "declare the work green" rule asks for.
## Section 3 (ice ON) asserts the mirror claim: generation MUST still bump
## on each snowline change there, so the fix has not gone too far and
## disabled invalidation for the case that matters.
##
## Section 5 measures real wall-clock cost with `Time.get_ticks_usec()`:
## a cache HIT (no param change), a genuine MISS (ice off, `peak_m`
## changed -- untouched by this fix, still busts the cache every time), and
## the fixed ice-off/snowline-change path, so the "close to a hit, not the
## ~480 ms miss" claim is a real measurement rather than the doc comment's
## cited figure.
##
##   Godot_v4.7.1-stable_win64_console.exe --path . --resolution 1600x900 _glaciallodkey_probe.tscn
##
## **Not `--headless`.** `_d6async_probe.gd` section 4 established that
## comparing texel data from `lod_synthesize_tile`'s returned `ImageTexture`
## needs a real rasterizer; this probe follows the same convention rather
## than assuming `Image::create_from_data` is exempt (`MISTAKES.md`, "Run a
## pixel probe").
##
## Exit 0 pass, 1 a real assertion failed, 2 the premise could not be set up
## (no `.gdextension`, generation failed, or the world never produced a real
## cold/high land cell to anchor the pixel-level check on).
## Result: an assertion with a timing section, windowed only (the header's command adds `--resolution 1600x900`;
## `_glaciallodkey_probe.tscn`). Prints `  ok   <name>  [detail]` rows (failures go to stderr as `  FAIL <name>`),
## `[BOOT] shell up`, `=== 1: ... ===` to `=== 5: ... ===` banners, `  info pivot cell ...` and `  HIT|MISS|FIX ...
## median <ms> ms (min..max, n=<n>)` timing rows, and `RESULT <n> checks, <n> failed`. Exit 0 when no check failed, 1
## otherwise, 2 when the premise could not be set up (`PROBE-CANNOT-RUN: ...` for headless, extension not loaded, no
## bridge or no `lod_synthesize_tile` forwarder, generation never finished; `[ABORT] ...` for no world, no freezing land,
## no tile).

var _fail := 0
var _checks := 0
var _br: Object

func _ok(name: String, cond: bool, detail: String = "") -> void:
	_checks += 1
	if cond:
		print("  ok   %s%s" % [name, ("  [%s]" % detail) if detail != "" else ""])
	else:
		_fail += 1
		printerr("  FAIL %s%s" % [name, ("  [%s]" % detail) if detail != "" else ""])

func _frames(n: int) -> void:
	for i in n:
		await get_tree().process_frame

## `lod_worker::LodWorker::generation`, exposed via `lod_worker_stats()`.
## Bumped only by an actual `LodSnapshot` rebuild (never a cache hit), which
## is what makes it the "rebuilt, not just happened to match" signal --
## `MISTAKES.md`'s "declare the work green" rule and "add a
## capability/staleness/cache key" rule both ask for this rather than
## inferring it from pixels alone.
func _gen() -> int:
	return int(_br.lod_worker_stats().get("generation", -1))

## Max absolute per-channel diff between two same-sized RGBA byte buffers, at
## pixel (x, y) of an image `w` pixels wide.
func _pixel_diff(a: PackedByteArray, b: PackedByteArray, w: int, x: int, y: int) -> int:
	var i := (y * w + x) * 4
	if i + 3 >= a.size() or i + 3 >= b.size():
		return -1
	var d := 0
	for c in 4:
		d = maxi(d, absi(int(a[i + c]) - int(b[i + c])))
	return d

func _ready() -> void:
	if DisplayServer.get_name() == "headless":
		printerr("PROBE-CANNOT-RUN: headless. Comparing lod_synthesize_tile's texel data needs a")
		printerr("  real rasterizer (MISTAKES.md, \"Run a pixel probe\"; the same reason _d6async_probe.gd requires windowed).")
		get_tree().quit(2)
		return
	if not ClassDB.class_exists("WorldGen"):
		printerr("PROBE-CANNOT-RUN: the .gdextension did not load.")
		get_tree().quit(2)
		return

	var app: Node = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await _frames(30)
	if app.open_project_dialog != null:
		app.open_project_dialog.hide()
	await _frames(15)
	_br = app.bridge
	if _br == null or _br.world_gen == null:
		printerr("PROBE-CANNOT-RUN: the shell exposed no bridge/world_gen.")
		get_tree().quit(2)
		return
	print("[BOOT] shell up")

	if not _br.has_method("lod_synthesize_tile"):
		printerr("PROBE-CANNOT-RUN: the loaded extension has no lod_synthesize_tile forwarder.")
		get_tree().quit(2)
		return

	# --- 1. a deliberately cold, high, glacial-pass-on world ---------------
	#
	# `passes.glacial_snowline` does not itself change the heightmap or
	# temperature raster (`params::invalidates` returns `None` for it -- read
	# in `params.rs` for this probe, not assumed), so the same generated
	# world can be re-rendered at two different snowlines with no regenerate
	# in between. What has to be real is COLD, HIGH ground with a real
	# catchment under it, which is a property of generation, set once here.
	print("\n=== 1: a cold, high, glacial-pass-on world ===")
	var wg = _br.world_gen
	wg.set_params({
		"peak_m": 6000.0,
		"climate.pole_temp": -35.0,
		"climate.lat_n": 75.0,
		"climate.lat_s": -75.0,
		"passes.glacial": true,
		"passes.glacial_snowline": 0.55,
		"glacier_ela_draw": false,
	})
	_br.generate({
		"seed": 1337, "width_km": 800.0, "grid_w": 512, "grid_h": 384,
		"sea_level": 0.42, "villages": false,
	})
	var spins := 0
	while _br.generating and spins < 2400:
		await get_tree().create_timer(0.25).timeout
		spins += 1
	if _br.generating:
		printerr("PROBE-CANNOT-RUN: generation never finished.")
		get_tree().quit(2)
		return
	await get_tree().create_timer(1.0).timeout
	_ok("the premise: the drawn ice of this world reads the snowline setting", wg.get_params().get("glacier_ela_draw") == false)
	_ok("world present", _br.has_world)
	if not _br.has_world:
		print("[ABORT] no world -- nothing else here can run")
		get_tree().quit(2)
		return

	# --- 2. find a real cold, high LAND cell to anchor the pixel check -----
	#
	# The pivot is found from the world's own fields (elevation, temperature)
	# the same way `_lodsweep_probe.gd`'s Aletsch sheet does -- the coldest
	# high land cell -- and it is independent of `glacial_snowline`, so it can
	# be found once, before either render.
	print("\n=== 2: locating a cold, high land cell ===")
	var g: Vector2i = _br.grid_size()
	var stride: int = maxi(1, g.x / 128)
	var best_score := -1e30
	var best := Vector2i(-1, -1)
	var best_t := 999.0
	var y := 0
	while y < g.y:
		var x := 0
		while x < g.x:
			var s: Dictionary = _br.sample_cell(x, y)
			if not s.is_empty() and s.get("water", "land") == "land":
				var t: float = float(s.get("temperature_c", 99.0))
				var e: float = float(s.get("elevation", 0.0))
				var score: float = e * 100.0 - t
				if score > best_score:
					best_score = score
					best = Vector2i(x, y)
					best_t = t
			x += stride
		y += stride
	_ok("found a cold, high land cell", best.x >= 0 and best_t < 0.0,
		"cell=%s temperature_c=%.2f" % [str(best), best_t])
	if best.x < 0 or best_t >= 0.0:
		print("[ABORT] this seed/config never produced freezing land -- not a real failure of the probe's target")
		get_tree().quit(2)
		return
	print("  info pivot cell %s, temperature_c=%.2f" % [str(best), best_t])

	# --- 3. ice ON: two renders of the SAME tile, only snowline changed ----
	print("\n=== 3: ice ON -- same tile, only glacial_snowline changed ===")
	var applied: int = _br.set_appearance({"ice_strength": 1.0})
	_ok("ice_strength recognised by set_appearance (teeth check)", applied == 1, "applied=%d" % applied)

	var tex_a: Texture2D = _br.lod_synthesize_tile(0, 0, 0)
	_ok("tile (0,0,0) synthesised at snowline 0.55", tex_a != null)
	if tex_a == null:
		print("[ABORT] no tile -- nothing else here can run")
		get_tree().quit(2)
		return
	var img_a := tex_a.get_image()
	var data_a := img_a.get_data()
	var w := img_a.get_width()
	var h := img_a.get_height()
	var gen_a := _gen()

	wg.set_params({"passes.glacial_snowline": 0.15})
	var tex_b: Texture2D = _br.lod_synthesize_tile(0, 0, 0)
	_ok("tile (0,0,0) synthesised at snowline 0.15", tex_b != null)
	var img_b := tex_b.get_image()
	var data_b := img_b.get_data()
	var gen_b := _gen()

	# Section 5's timing MISS baseline needs a `gen_a`/`gen_b` sanity check
	# too, and this is the sanity check that matters most: with ice ON the
	# fix must NOT have gone further than the task asked and disabled
	# invalidation for the case where the snowline genuinely changes the
	# pixels. If this ever reads equal, the gate below is wrong in the
	# direction that ships stale ice.
	_ok("ice ON: the cache WAS invalidated by the snowline change (the fix must not over-gate)",
		gen_b > gen_a, "gen_a=%d gen_b=%d" % [gen_a, gen_b])

	_ok("the two renders are the same size (a precondition for the diffs below)",
		img_b.get_width() == w and img_b.get_height() == h,
		"%dx%d vs %dx%d" % [w, h, img_b.get_width(), img_b.get_height()])

	# Whole-tile diff: not just "differs somewhere" -- the count of visibly
	# differing pixels, and where the single biggest change landed.
	var differing := 0
	var max_diff := -1
	var max_at := Vector2i(-1, -1)
	for py in h:
		for px in w:
			var d := _pixel_diff(data_a, data_b, w, px, py)
			if d > 10:
				differing += 1
			if d > max_diff:
				max_diff = d
				max_at = Vector2i(px, py)

	_ok("a real region of pixels changed, not a stray one or two (ice ON)",
		differing >= 8, "differing=%d of %d px" % [differing, w * h])
	_ok("the single biggest change is a real visible step, not rounding noise",
		max_diff >= 20, "max_diff=%d at %s" % [max_diff, str(max_at)])

	# Where the biggest change landed should itself be cold land -- ties the
	# measured diff back to the glacier/snow region rather than trusting that
	# a diff anywhere in the tile must mean the right thing changed.
	if max_at.x >= 0:
		var mgx: int = clampi(int(round(float(max_at.x) / float(w) * float(g.x))), 0, g.x - 1)
		var mgy: int = clampi(int(round(float(max_at.y) / float(h) * float(g.y))), 0, g.y - 1)
		var ms: Dictionary = _br.sample_cell(mgx, mgy)
		var mt: float = float(ms.get("temperature_c", 99.0))
		var mwater: String = ms.get("water", "land")
		_ok("the biggest change sits on cold land (ties the pixel diff to the ice/snow region)",
			mwater == "land" and mt < 5.0,
			"grid=(%d,%d) water=%s temperature_c=%.2f" % [mgx, mgy, mwater, mt])

	# --- 3b. today's default: the ice follows the latitude's own line ------
	#
	# The switch is an input of the drawn ice like the snowline, and no stage version moves with it, so the key has to carry it.
	print("\n=== 3b: ice ON, the ice line of the latitude (today's default) ===")
	wg.set_params({"glacier_ela_draw": true})
	var tex_e: Texture2D = _br.lod_synthesize_tile(0, 0, 0)
	var data_e := tex_e.get_image().get_data() if tex_e != null else PackedByteArray()
	var gen_e := _gen()
	_ok("the switch invalidates the cache", gen_e > gen_b, "gen_b=%d gen_e=%d" % [gen_b, gen_e])
	_ok("the switch moves the drawn ice", data_e.size() == data_b.size() and data_e != data_b)
	wg.set_params({"passes.glacial_snowline": 0.55})
	var tex_f: Texture2D = _br.lod_synthesize_tile(0, 0, 0)
	_ok("with the switch on, the snowline setting moves no pixel", tex_f != null and data_e.size() > 0 and tex_f.get_image().get_data() == data_e)
	wg.set_params({"glacier_ela_draw": false})

	# --- 4. ice OFF: the companion assertion (task step 3) -----------------
	#
	# `lod_cache_key` now gates the `glacial_snowline` term on
	# `ice_strength > 0.0` (fixed this pass; used to fold it in
	# unconditionally). Two claims, not one:
	#   (a) PIXEL -- the two renders below must still be byte-identical.
	#       Unaffected by the fix either way, since the fix only changes
	#       whether a rebuild HAPPENS, never what a rebuild PRODUCES.
	#   (b) CACHE -- with ice already off, changing ONLY the snowline must
	#       leave `generation` unmoved, i.e. no rebuild happened at all.
	#       This is the assertion the task asked to add: without it, (a)
	#       alone cannot tell "rebuilt but happened to match" apart from
	#       "not rebuilt".
	print("\n=== 4: ice OFF -- same snowline change must move NO pixel and NOT rebuild ===")
	var applied_off: int = _br.set_appearance({"ice_strength": 0.0})
	_ok("ice_strength off recognised (teeth check)", applied_off == 1, "applied=%d" % applied_off)

	# Establish ice-off at snowline 0.55 first, so the state going into the
	# isolated test below is settled -- this call is EXPECTED to rebuild
	# (the appearance itself just changed), so it is not part of claim (b).
	wg.set_params({"passes.glacial_snowline": 0.55})
	var tex_c: Texture2D = _br.lod_synthesize_tile(0, 0, 0)
	_ok("tile (0,0,0) synthesised, ice off, snowline 0.55", tex_c != null)
	var data_c := tex_c.get_image().get_data() if tex_c != null else PackedByteArray()
	var gen_before_isolated := _gen()

	# The isolated test: from here, the ONLY thing that changes is the
	# snowline. Ice stays off throughout.
	wg.set_params({"passes.glacial_snowline": 0.15})
	var tex_d: Texture2D = _br.lod_synthesize_tile(0, 0, 0)
	_ok("tile (0,0,0) synthesised, ice off, snowline 0.15", tex_d != null)
	var data_d := tex_d.get_image().get_data() if tex_d != null else PackedByteArray()
	var gen_after_isolated := _gen()

	_ok("with ice off, the same snowline change moves NO pixel (structurally does not need to bust the cache)",
		tex_c != null and tex_d != null and data_c == data_d,
		"%d bytes compared" % data_c.size())
	_ok("with ice off, the same snowline change does NOT invalidate the cache at all (the fix's actual claim)",
		gen_after_isolated == gen_before_isolated,
		"gen_before=%d gen_after=%d" % [gen_before_isolated, gen_after_isolated])

	# --- 5. real wall-clock cost, not the doc comment's cited ~480 ms ------
	#
	# Three measurements, same tile, same world, each isolated to ONE
	# param change so the number is attributable:
	#   HIT  -- call again with NOTHING changed. A cache hit plus one
	#           tile's colour pass (the doc comment's other cited figure,
	#           5.98 ms on all cores).
	#   MISS -- change `ao_strength` (an appearance field, always folded
	#           into the key via `appearance_fingerprint`, untouched by
	#           this fix, and not a `params::invalidates` key so no
	#           pipeline recompute rides along) to force a genuine
	#           `LodSnapshot` rebuild -- the same rebuild the OLD
	#           `glacial_snowline` term forced on every ice-off snowline
	#           change.
	#   FIX  -- the exact ice-off/snowline-change operation from section 4,
	#           repeated here purely for its own timing.
	# `MISTAKES.md`: "quote a timing -- run the harness alone, median with
	# min..max, never a point estimate". Five samples each, run serially,
	# nothing else on the machine competing for this process.
	print("\n=== 5: real timing -- HIT vs. MISS vs. the fixed ice-off/snowline path ===")

	var hit_samples: Array[float] = []
	for i in 5:
		var t_hit := Time.get_ticks_usec()
		_br.lod_synthesize_tile(0, 0, 0)
		hit_samples.append(float(Time.get_ticks_usec() - t_hit) / 1000.0)
	hit_samples.sort()
	var hit_med: float = hit_samples[hit_samples.size() / 2]
	print("  HIT  (nothing changed, tile-colour cost only): median %.2f ms (%.2f..%.2f, n=%d)" %
		[hit_med, hit_samples[0], hit_samples[-1], hit_samples.size()])

	var miss_toggle := 0.10
	var miss_samples: Array[float] = []
	for i in 5:
		miss_toggle = 0.90 if miss_toggle < 0.5 else 0.10
		var t0 := Time.get_ticks_usec()
		_br.set_appearance({"ao_strength": miss_toggle})
		_br.lod_synthesize_tile(0, 0, 0)
		miss_samples.append(float(Time.get_ticks_usec() - t0) / 1000.0)
	miss_samples.sort()
	var miss_med: float = miss_samples[miss_samples.size() / 2]
	print("  MISS (ao_strength toggled, full rebuild): median %.2f ms (%.2f..%.2f, n=%d)" %
		[miss_med, miss_samples[0], miss_samples[-1], miss_samples.size()])

	var fix_snowline := 0.10
	var fix_samples: Array[float] = []
	for i in 5:
		fix_snowline = 0.55 if fix_snowline < 0.3 else 0.10
		var t1 := Time.get_ticks_usec()
		wg.set_params({"passes.glacial_snowline": fix_snowline})
		_br.lod_synthesize_tile(0, 0, 0)
		fix_samples.append(float(Time.get_ticks_usec() - t1) / 1000.0)
	fix_samples.sort()
	var fix_med: float = fix_samples[fix_samples.size() / 2]
	print("  FIX  (ice off, snowline changed, gated key): median %.2f ms (%.2f..%.2f, n=%d)" %
		[fix_med, fix_samples[0], fix_samples[-1], fix_samples.size()])

	_ok("the fixed ice-off/snowline path is far closer to a HIT than to a genuine MISS",
		fix_med < miss_med * 0.5,
		"fix_med=%.2f ms miss_med=%.2f ms" % [fix_med, miss_med])

	print("\nRESULT %d checks, %d failed" % [_checks, _fail])
	get_tree().quit(1 if _fail > 0 else 0)
