extends RefCounted
## MS-8 (`MOBILE_SHELL_PROPOSAL.md` section 2.3, Ruling DT): New World's AUTO-POPULATE.
##
## **What this is.** The policy for which of four existing passes run after a new world's terrain is
## generated, and the runner that runs them. It holds no pass of its own: every pass goes through the
## very handler its menu button runs (`CivilizationWorkspace._populate_world_now`,
## `InfrastructureWorkspace._generate_roads`, `CivilizationWorkspace._lm_run`,
## `CartographyWorkspace._regenerate_labels`), so "a new world with all four on equals Generate plus
## the four passes run by hand" is true by construction, and `_autopopulate_probe.gd` measures it.
## There is no `class_name`, so adding this file needs no `godot --headless --import` pass.
##
## **What it must never do.** Re-implement a pass; run any pass when the world did not generate; run a
## pass the user switched off; run Routes without Settlements (routes connect settlements, and
## `civ_auto_routes` refuses an empty roster).
##
## **A switch that is off must leave its product absent (owner report, 2026-11-13: "generating roads, labels, the
## toggle in new world seems to have no effect").** Generating a world is not terrain alone: `WorldGen::absorb`
## computes the whole civ layer (settlements, ways, provinces) on every generate, and the shell's
## `generation_finished` listener runs the labelling pass, so each of those products exists before any pass here
## has run, and a switch that merely did not run its pass changed nothing. `run` therefore also removes what
## Generate itself made for each switch that is off, through the very handler of the button that removes it by
## hand (`CivilizationWorkspace._clear_places_now` and `_clear_territory_now`,
## `InfrastructureWorkspace._clear_ways_now`, `CartographyWorkspace.clear_generated_labels`), so "Routes off"
## equals "Generate, then Clear ways" by construction. Settlements off clears them BEFORE the later passes, so
## landmarks and names are made over a world with none rather than over a roster the user declined.
##
## **Settlements and Routes reuse what Generate made instead of re-running it (2026-12-01).** `WorldGen::absorb` already ran
## the whole civ pipeline (`compute_civilisation`) on this very generate, with the same world, parameters, roster cultures
## and no forced lakes; `civ_populate` (the Settlements handler's engine call) re-derives exactly that, and `civ_auto_routes`
## (the Routes handler's) rebuilds the same network over the same places. Measured on the 6T (build v.26.12.01-001, default
## region): the two re-runs cost about 18 s and 11 s after a 17.6 s absorb, so a phone user waited three times the civ cost
## for an unchanged result. Measured identical on desktop before this change (settlements, ways, sea lanes and provinces
## digests equal after Generate, after `civ_populate` and after `civ_auto_routes`; seeds 4242 at 192 and 1024 cells, 1 and 77
## at 512), and `_autopopulate_probe.gd`'s `full` leg compares this path with the by-hand re-run on every form. So `run`
## keeps Generate's civ layer and only does what the handlers do around their engine call: mark the world unsaved and
## refresh the views. `run` is only ever called straight after a successful Create (`NewWorldDialog._on_created_world`), so
## nothing can have edited the civ layer in between. The row says `"reused": true` so a probe and a reader can tell.
## Never extend this to a pass that runs after anything other than a fresh Generate: there the re-run is the point.

## **Order, and one deliberate departure from the proposal's table.** The table lists Names before
## Landmarks. The labelling pass reads the landmark store (`WorldGen::label_world` passes
## `landmark_store.last` as `LabelWorld.landmarks`), so names run first would name no landmark and the row's
## own promise ("place, region, water and landmark names") would be false. The order here is
## settlements, routes, landmarks, names; the proposal's section 2.3 carries the same correction.

const KEY_SETTLEMENTS := "settlements"
const KEY_ROUTES := "routes"
const KEY_LANDMARKS := "landmarks"
const KEY_NAMES := "names"

## The run order (see the class doc for why Names is last). A literal list on purpose: the probe asserts
## it as a literal, and a reorder is a behaviour change that needs an owner-visible reason.
const ORDER: Array[String] = [KEY_SETTLEMENTS, KEY_ROUTES, KEY_LANDMARKS, KEY_NAMES]

## Ruling DT, question Q4: auto-populate is on by default, all four.
const DEFAULT_ON := true

## Whether Settlements and Routes keep the civ layer Generate's `absorb` just computed rather than re-running it (see the class
## doc, 2026-12-01). A literal so the mutant is one word: `false` restores the re-run, and `_autopopulate_probe.gd`'s `full` leg
## then fails its "reused" check while every digest stays equal (the re-run is identical, which is why it can be skipped).
const REUSE_GENERATED_CIV := true

## The caption shown on the greyed Routes switch while Settlements is off.
const REASON_ROUTES_NEED_SETTLEMENTS := "needs settlements to connect"
## The caption shown on the four switches while the master switch is off.
const REASON_MASTER_OFF := "turn on Auto-populate the world"

## The passes to run, in order, for these switch states. `master` is the "Auto-populate the world" switch and
## `on` maps each key in `ORDER` to its own switch. Routes is dropped when Settlements is off, whatever its
## own switch says: the UI greys it, and this is the second guard for a caller that bypasses the UI.
static func plan(master: bool, on: Dictionary) -> Array[String]:
	var out: Array[String] = []
	if not master:
		return out
	for key in ORDER:
		if not bool(on.get(key, false)):
			continue
		if key == KEY_ROUTES and not bool(on.get(KEY_SETTLEMENTS, false)):
			continue
		out.append(key)
	return out

## Runs `passes` (a result of `plan`) over the world that has just generated, in the order given, through the
## workspaces `app` holds. Returns one row per pass, `{"pass": key, "ran": bool}` plus `"reason"` only when it
## did not run (a missing workspace or handler); a pass the engine itself refused reports that through its own
## workspace note and status line, exactly as when pressed by hand. Awaited by the caller.
##
## Then, for each of the four switches that is **not** in `passes`, removes what Generate made of that product
## (see the class doc), reported as an extra row `{"pass": key, "ran": false, "dropped": true}` so a probe and a
## status line can say what happened; a row appears only when a handler was reachable, never for a product that
## was not there to remove. An empty `passes` (the master switch off) therefore leaves the terrain alone.
static func run(app: Node, passes: Array) -> Array:
	var rows: Array = []
	var civ: Node = _workspace(app, "CivilizationWorkspace")
	var carto: Node = _workspace(app, "CartographyWorkspace")
	var infra: Object = civ.get("_infra") if civ != null else null
	## Settlements off: Generate's settlements, ways, sea lanes and journeys go, and its territory and provinces with
	## them, BEFORE any later pass reads them. `civ_clear_places` leaves territory alone (its own doc), so both
	## buttons' handlers run, as pressing "Clear places" then "Clear territory" would.
	if KEY_SETTLEMENTS not in passes and civ != null and civ.has_method("_clear_places_now") 			and civ.has_method("_clear_territory_now"):
		civ._clear_places_now()
		civ._clear_territory_now()
		rows.append({"pass": KEY_SETTLEMENTS, "ran": false, "dropped": true})
	for key in passes:
		var row := {"pass": String(key), "ran": false}
		match String(key):
			KEY_SETTLEMENTS:
				if civ != null and REUSE_GENERATED_CIV and civ.has_method("_after_civ_layer_replaced"):
					## Generate's own civ layer is the product (class doc): what `_populate_world_now` does around its
					## engine call, without the call.
					civ.bridge.mark_world_dirty()
					civ._after_civ_layer_replaced()
					row["ran"] = true
					row["reused"] = true
					if KEY_ROUTES not in passes and infra != null and infra.has_method("_clear_ways_now"):
						infra._clear_ways_now()
						row["ways_dropped"] = true
				elif civ != null and civ.has_method("_populate_world_now"):
					await civ._populate_world_now()
					row["ran"] = true
					## The settlements pass builds the road network too (`civ_populate` reports "N ways"), so with
					## Routes off those ways are removed here, after it and before anything else reads them.
					if KEY_ROUTES not in passes and infra != null and infra.has_method("_clear_ways_now"):
						infra._clear_ways_now()
						row["ways_dropped"] = true
				else:
					row["reason"] = "the CIVIL workspace is not mounted"
			KEY_ROUTES:
				if infra != null and REUSE_GENERATED_CIV and infra.has_method("_refresh_map_ways"):
					## Generate's ways are the network `civ_auto_routes` would rebuild over the same places (class doc).
					civ.bridge.mark_world_dirty()
					infra._refresh_map_ways()
					row["ran"] = true
					row["reused"] = true
				elif infra != null and infra.has_method("_generate_roads"):
					await infra._generate_roads()
					row["ran"] = true
				else:
					row["reason"] = "the routes panel is not mounted"
			KEY_LANDMARKS:
				if civ != null and civ.has_method("_lm_run"):
					await civ._lm_run()
					row["ran"] = true
				else:
					row["reason"] = "the CIVIL workspace is not mounted"
			KEY_NAMES:
				if carto != null and carto.has_method("_regenerate_labels"):
					carto._regenerate_labels()
					row["ran"] = true
				else:
					row["reason"] = "the CARTO workspace is not mounted"
		rows.append(row)
	## Names off: the labelling pass the shell runs on every `generation_finished` is undone (hand-placed labels stay).
	if KEY_NAMES not in passes and carto != null and carto.has_method("clear_generated_labels"):
		carto.clear_generated_labels()
		rows.append({"pass": KEY_NAMES, "ran": false, "dropped": true})
	return rows

## The one workspace of script class `cls` that `app` built (`DccApp._workspaces`), or null. Matched by the
## script's global class name so no workspace file is preloaded here.
static func _workspace(app: Node, cls: String) -> Node:
	var list: Variant = app.get("_workspaces")
	if not (list is Array):
		return null
	for w in list:
		var s: Script = (w as Object).get_script() as Script
		if s != null and s.get_global_name() == cls:
			return w as Node
	return null
