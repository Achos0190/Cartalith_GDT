"""RR-4 part 1: the sorting table (`sorting.tsv`), one row per test.

Usage: python -I sort.py <tests.json> <E0.json> <E1.json> <ledger.tsv> <out.tsv>
`tests.json` is the list of the tests of f391e1789 (name, file, line; made by reading the sources). The classes below were
written by reading each test and the place where the app calls the same function; two runs (`experiments.py`) check them:
a test that goes red in E1 (RR-5's switches on in the HTML's own settings) leans on an off branch RR-5 takes out, so it may not
stand here as (a) with "nothing to do".

Class a: the app runs this code with these arguments. b: it runs it with others, through a switch that stays. c: only the
HTML's order or the off branch of one of RR-5's switches. The script fails on a golden test no rule names, on a rule that names
none, and on a red test of E1 without a row."""
import json, re, sys, collections

STAGE = "`stage_reference_app.txt` (new)"
CIV = "`civ_record_app.txt` (new)"
LOOK = "`export_raster.rs::empty_stacks_render_every_consumer_byte_identical_to_head` (stands since ET-C2: the app's four looks on screen, export and tile)"
OLD = "the old value stays: a project saved without the switch still runs it"
A = "the same function, the same arguments"
FROZEN = "the same functions; the world is a frozen one without a rock column, as an old project opens"
# (part of the file, pattern of the name, class, what it tests, how the app runs it, what becomes of it, unsure)
R = [
 # ---- assets, io, spatial, noise, rng, jsmath: pure functions of their arguments
 ("cartalith-assets/", ".", "a", "library, pack files, scatter rules, slicer, zip", A, "stays", ""),
 ("golden_parity_real_export", ".", "a", "reading a real project of the HTML version", A + ": the app opens such files", "stays", ""),
 ("cartalith-io/", ".", "a", "save writer, tile packing, manifest, GeoJSON", A, "stays", ""),
 ("cartalith-spatial/", ".", "a", "distances, areas, brush discs, pyramid, regions", A, "stays", ""),
 ("cartalith-noise/", ".", "a", "hash and value noise", A, "stays", ""),
 ("cartalith-rng/", ".", "a", "mulberry32", A, "stays", ""),
 ("cartalith-jsmath/", ".", "a", "our own sin, pow, tanh and the rest, bit for bit", A, "stays: the numbers were V8's and are ours now", ""),
 # ---- climate
 ("golden_parity_weather", ".", "b", "`simulate_weather`", "rain is up-sampled by a B-spline (`climate.rain_bspline`), here bilinear", STAGE + ": rainfall and what it feeds; " + OLD, ""),
 ("golden_parity_moisture", ".", "b", "`apply_climate_moisture_correctors`", "the `_with` form at the B-spline (`climate.rain_bspline`), here bilinear", STAGE + ": rainfall; " + OLD, ""),
 ("cartalith-climate/", ".", "a", "temperature, wind, currents, tides, geoid, climate classes, windthrow", A, "stays", ""),
 # ---- erosion
 ("golden_parity_passes", "^glacial_kernel", "b", "`glacial_kernel`", "`glacial_kernel_rows`: the snowline per row in metres (`passes.glacial_ela`), here a share of the peak", STAGE + ": own_ice, every pass's world; " + OLD, ""),
 ("golden_parity_passes", "^(coastal_process|hillslope_diffuse)", "b", "`coastal_process`, `hillslope_diffuse`", "the `_to` form with the higher top of the world (`tect.high_ceiling`), here 1", STAGE + ": own_rock, own_no_carve; " + OLD, ""),
 ("golden_parity_thermal", ".", "a", "`erode_thermal`", "the app calls its variants; the rule for one slope is this one", "stays", "no line of the app calls the function by this name"),
 ("cartalith-erosion/", ".", "a", "drops, rebound, stream power, velocity, sediment, tide", A + " (the Erode tool and the generation's passes)", "stays", ""),
 # ---- hydrology
 ("golden_parity_flow", ".", "b", "`compute_flow`", "routed over rough ground, through basins, drained as one (`rough_routing`, `basin_routing`, `integrate_drainage`), here plain", STAGE + ": flow_discharge; " + OLD, ""),
 ("golden_parity_river", ".", "b", "`build_channels`", "on the drainage above", STAGE + ": channels, stream_order; " + OLD, ""),
 ("cartalith-hydrology/", ".", "a", "river lines: trace, descent, width, splitting", A, "stays", ""),
 # ---- terrain
 ("golden_parity_volc_craters", "simple|provinces", "b", "`stamp_volcanoes_simple`, `stamp_volcanoes_provinces`", "shaped by kind (`volc.edifice_model`, `volc.provinces`), here cones only", STAGE + ": volcanic_field, volcanoes; " + OLD, ""),
 ("golden_parity_volc_craters", "stamp_craters", "b", "`stamp_craters`", "as many as the age gives (`crater.physical_model`), here a fixed number", STAGE + ": impact_field; " + OLD, ""),
 ("golden_parity_volc_provinces", ".", "b", "`stamp_volcanoes_provinces`", "shaped by kind (`volc.edifice_model`), here cones only", STAGE + ": volcanic_field, volcanoes; " + OLD, ""),
 ("golden_parity_orogeny_v236", "raw_count", "c", "the raw neighbour count that joins plate borders", "never: off branch of `tect.boundary_crossing_number`", "goes with RR-5; the crossing number has `the_crossing_number_tracer_is_v271s` beside it", ""),
 ("golden_parity_orogeny_v236", "separate_the_two", "a", "that the fixtures tell the two border rules apart", "only one of the two rules", "stays until RR-5, which leaves one rule and nothing to tell apart", "it needs both rules, so it may go with the raw count"),
 ("golden_parity_orogeny_v236", "crossing_number", "a", "the crossing number that joins plate borders", A, "stays", ""),
 ("golden_parity_orogeny.rs", ".", "a", "`build_orogeny_field`", A + " on a map without World Structure (`stages/substrate.rs`)", "stays", ""),
 ("cartalith-terrain/", ".", "a", "plates, warp, height, stress, age, blur, sculpt, fjords, landforms, tiles", A, "stays", ""),
 # ---- engine
 ("golden_parity_pipeline", ".", "c", "`generate_terrain` up to the carve", "never: the HTML's order (`tails::tail_reference`) at the HTML's settings", "goes with RR-5; " + STAGE, ""),
 ("golden_parity_carve", "generate_terrain", "c", "`generate_terrain` whole, and the frozen worlds against the HTML's", "never: the HTML's order at the HTML's settings", "goes with RR-5; " + STAGE + ". The frozen worlds stay as they are (`pre_rv1_world.rs`)", ""),
 ("golden_parity_carve", "capture_is_whole", "a", "the file of frozen worlds", "no code of the app: it guards the input of the civ rows below", "stays", ""),
 ("cartalith-engine/", ".", "a", "baking, GeoJSON, region export, water under a sculpt", A, "stays", ""),
 # ---- render
 ("golden_parity_render", ".", "b", "`render::cell_color` at `js_reference()`", "the app's looks", LOOK + "; the reference look stays in the app as a look, and so does this value", ""),
 ("golden_parity_tile_biome", "^golden_", "b", "`render_biome_tile_rgba` at the reference look", "the app's looks, through `render_biome_tile_rgba_rivers`", LOOK + "; " + "the old value stays for the reference look", ""),
 ("cartalith-godot/", ".", "a", "the look's helpers; the tile against the screen, its seams and its cost", A, "stays", ""),
 # ---- civilisation
 ("golden_parity_hierarchical_network", ".", "b", "`civ_hierarchical_network_topology`", "the `_with` form with the map's own crossings (`civ.map_crossings`), here the flow gate", CIV + ": road_edges, ways; " + OLD, ""),
 ("golden_parity_road_consolidation", "^road_consolidation", "b", "`civ_consolidate_and_smooth_ways` after the road graph above", "`civ_consolidate_merged_ways`: shared trunks (`civ.merge_ways`), here each road by itself", CIV + ": ways; " + OLD, ""),
 ("golden_parity_sea_routes", ".", "b", "`civ_sea_routes`", "`civ_sea_routes_lanes`: shared lanes, with currents and wind (`civ.sea_lanes`), here pair by pair", CIV + ": sea_routes; " + OLD, ""),
 ("golden_parity_village_seeding", ".", "b", "`civ_seed_villages`", "`civ_seed_villages_on_rivers`: held to the map's rivers (`civ.map_rivers`), here free", CIV + ": settlements, village_tids; " + OLD, ""),
 ("golden_parity_settlement_naming", "^settlement_naming", "b", "`name_and_populate_settlements`", "the `_with_rng` form with each faction's culture, here none", CIV + ": settlements; " + OLD, ""),
 ("golden_parity_settlement_placement", ".", "b", "`place_settlements_with_water_edge_snap`", "`place_settlements_on_rivers`: ports and river towns sited by the map's own rivers (`civ.map_rivers`, `civ.harbour_box`), here by the rebuilt network", CIV + ": settlements, territory; " + OLD, ""),
 ("golden_parity_road_network", ".", "a", "`build_travel_cost`, and the older `build_road_network`", FROZEN + ". `build_road_network` has no caller in the app", "stays", "`build_road_network` is called by no line of the app"),
 ("golden_parity_(affordance|biome|carrying|faction_agg|resource|settlement_prereqs|settlement_suit|smelting|waterbodies|civ_tools)", ".", "a", "the layers a civilisation stands on: rock, soil, water, biome, food, ores, sites, summaries, the route tools", FROZEN, "stays", ""),
 ("golden_parity_settlement_population", "tier_for", "a", "`civ_tier_for_population`", A, "goes: each of its rows stands in `tier_for_population_matches_the_full_six_tier_reference_table`", ""),
 ("golden_parity_wildlife", "real_world|current_wildlife", "a", "ecoregions and wildlife", A, "stays", ""),
 ("cartalith-civ/", ".", "a", "labels, roads' centrality, timeline, recovery, villages' tracks, town adapter, rosters, armies, names", A, "stays", ""),
 # ---- urban
 ("cartalith-urban/src/(growth|generate|plaza|blocks)", ".", "a", "parcels, markets, blocks, whole towns", A + " but for the switches of the later town rulings, which stay", "stays; the app's own towns stand in `town_freeze` and the town tests of `cartalith-civ`", "the later town rules are off here; their own tests hold them on"),
 ("cartalith-urban/", ".", "a", "geometry, search, walls, streets, sites", A, "stays", ""),
]
# The guards of the HTML path that do not say golden. Same columns, by hand: test (or file), where, class, ...
U = [
 ("stage_reference_worlds, traced::stage_reference_traces", "cartalith-engine/tests/stage_reference.rs", "c", "19 worlds in the HTML's order (`fixtures/stage_reference.txt`)", "never", "goes with RR-5; `worlds_at_the_apps_settings_are_as_recorded` and `stage_reference_traces_app` (new)", ""),
 ("stage_reference_worlds_causal, traced::stage_reference_traces_causal", "cartalith-engine/tests/stage_reference.rs", "c", "8 worlds in the app's order at settings of 2026-12-21, the later fixes off", "never at those settings", "goes with RR-5; the same two new ones", ""),
 ("traced::every_switch_reaches_a_reference_world", "cartalith-engine/tests/stage_reference.rs", "c", "that the 19 worlds reach every branch", "never", "goes with RR-5; `every_switch_reaches_a_world_at_the_apps_settings` (new) has the branches that stay", ""),
 ("invariants::i8_, i10_, no_world_keeps_, causal_a_recompute_", "cartalith-engine/tests/stage_reference.rs", "a", "rules every finished world keeps, in both orders", "one of the two orders", "stays; RR-5 takes the HTML's order out of each", ""),
 ("the rows of `tail_reference` in `stage_graph.txt`, no_stage_is_lost_between_the_orders, the_tail_switch_is_read_once", "cartalith-engine/tests/stage_graph.rs", "c", "the HTML's order of the stages, and the switch between the two orders", "never", "goes with RR-5; the rows of `tail_causal` stay", ""),
 ("the_recorded_worlds_follow_the_graph", "cartalith-engine/tests/stage_graph.rs", "a", "that the traces of the recorded worlds follow the graph", "one of the two orders", "stays, and reads the new record too; RR-5 takes the two older ones out", ""),
 ("switch_dump: the lines DUMPE", "cartalith-godot/tests/switch_dump.rs", "a", "the HTML's settings, every field (GT-switch)", "no world is made with them, but `params::defaults` starts from them; an old project's missing keys come from `LOADS_WHEN_ABSENT`", "the lines of RR-5's switches go with them; the rest stays while `WorldParams::defaults` does", "nearly (c): it guards settings no user meets. `WorldParams::defaults` stays (RR-5b), so its lines have a reader"),
 ("exactly_the_ruled_divergences_ship_at_the_app_boundary", "cartalith-godot/tests/params_mapping.rs", "a", "the app's settings against the HTML's, field by field", "`params::defaults`", "stays; RR-5 takes its switches out of the list", ""),
 ("the_shipped_defaults_generate_a_different_world_from_the_parity_baseline", "cartalith-godot/tests/params_mapping.rs", "a", "that the app's settings reach the generation", "one of the two worlds", "stays", ""),
 ("every_fix_switch_is_on_whatever_a_save_says, an_old_save_regenerates_with_the_fixes, an_old_save_without_the_causal_belts_...", "cartalith-godot/tests/params_mapping.rs", "a", "what an old project gets when it is opened and made again", A, "stays; RR-5 takes the off side of its switches out", ""),
 ("the 24 tests `a_save_without_..` and `the_.._loads_off`", "cartalith-godot/tests/params_mapping.rs", "a", "the value of a setting an old project does not carry", A, "joined: `a_save_without_a_switch_reloads_as_it_was_made`", ""),
]

def main(tests, runs, ledger, out):
    T = json.load(open(tests, encoding="utf8"))
    red = [{(p, n) for p, n in json.load(open(r, encoding="utf8"))} for r in runs]
    gold = [t for t in T if re.search("golden", t["name"] + t["file"])]
    used, rows = collections.Counter(), []
    joined = {}
    for line in open(ledger, encoding="utf8").read().splitlines()[1:]:
        f, old, new, _ = line.split("\t")
        joined[f, old] = new
    def reds(t):
        """E1: whether the test went red there and not in E0."""
        k = (t["prog"], t["name"])
        return ["red" if k in red[1] and k not in red[0] else ""]
    def fate(t, text):
        """What becomes of a test, with where it stands now and how its world was cut loose from RR-5's switches."""
        if reds(t)[0] and "/civ_it/golden" in t["file"]:
            text += ". Its world is read from the frozen file since RR-4, so E1 cannot reach it any more"
        new = joined.get((t["file"], t["name"]))
        return text + (f". Now a case of `{new.split('::')[-1]}`" if new and not text.startswith("goes") else "")
    for t in gold:
        name = t["name"].split("::")[-1]
        for k, (f, n, cls, what, app, end, unsure) in enumerate(R):
            if re.search(f, t["file"]) and re.search(n, name):
                used[k] += 1
                rows.append([t["name"], f"{t['file']}:{t['line']}", cls, what, app, fate(t, end), unsure, *reds(t)])
                break
        else:
            sys.exit(f"no rule for {t['file']} {t['name']}")
    idle = [R[k][:2] for k in range(len(R)) if not used[k]]
    assert not idle, f"rules that name no test: {idle}"
    named = {r[0] for r in rows}
    rows += [[n, f, cls, what, app, end, unsure, ""] for n, f, cls, what, app, end, unsure in U]
    # What E1 turns red and no row above names: the other tests that lean on an off branch of RR-5's switches.
    text = " ".join(u[0] for u in U)
    for t in T:
        e1 = reds(t)[0]
        short = t["name"].split("::")[-1]
        if e1 and t["name"] not in named and short not in text:
            rows.append([t["name"], f"{t['file']}:{t['line']}", *OTHER(t), e1])
    head = ["test", "where", "class", "what it holds", "how the app runs that", "what becomes of it", "unsure", "red in E1"]
    with open(out, "w", encoding="utf8", newline="\n") as f:
        f.write("\n".join("\t".join(r) for r in [head] + rows) + "\n")
    n = collections.Counter((r[2], "golden" if r[0] in named else "other") for r in rows)
    print(len(gold), "golden;", dict(n), ";", sum(bool(r[6]) for r in rows), "unsure")

# Switches RR-5 takes out (REFACTOR_PLAN.md, RR-5a), as the tests write them.
RR5 = """causal_tail own_age age_weathering seam_fit largest_sea_open geology_cover rebound_lifts_beds collapse_below_sea
rock_column relief_reads_rock young_after_ice height_limit lava_course crater_keep_out sea_floor_earth peak_earth hypsometry_ii
hypsometry_il hypsometry_ki hypsometry_kq geology_carve geology_model orogen_gully_irregular boundary_crossing_number
planet_window belt_zones belt_folds belt_causal belt_sheets belt_rock cinder_floor_cull super_scalloped_rim
maar_water_sites""".split()
# Read one by one: nothing is left of these when the switch is gone, because all they say is that it changes nothing somewhere.
ONLY_OFF = """the_switch_is_off_and_inert_without_the_physical_model geology_stage_leaves_every_other_array_bit_identical
with_the_switch_off_rock_reads_change_nothing a_world_without_a_rock_column_does_not_change""".split()
# This stood in the list above until the independent check (`check.md`): it also held that a region never reaches round itself.
REGION = "a_regional_map_does_not_change"
# These hold a recorded number of a world at the HTML's settings.
PINNED = "a_world_structure_world_uses_the_derived_knobs a_world_without_world_structure_is_untouched".split()

def OTHER(t):
    """Class, content and fate of a test without the word golden that E1 turns red. No row here is a deletion made by RR-4."""
    doc = " ".join((t["doc"] or "").replace("///", " ").replace("\t", " ").split())
    doc = re.sub(r"^MUTATION.*?Protects", "Protects", doc)
    first = re.split(r"(?<=[.;]) |: (?=[a-z*])", re.sub(r"^Protects:? ", "", doc))[0][:170]
    name = t["name"].split("::")[-1]
    if name in ONLY_OFF:
        return ["c", first, "never with the switch off", "goes with RR-5: it only says that the switch changes nothing somewhere", ""]
    if name == REGION:
        return ["a", "a regional map never reaches round itself, whatever is stamped on it", "every regional map, with `seam_fit` on",
                "stays, in a form that needs no switch: `seam_fit.rs::nothing_on_a_region_reaches_round_it`", ""]
    if name in PINNED:
        return ["b", first, "the app's settings", "the number goes with RR-5; " + STAGE, ""]
    sets = [s for s in RR5 if re.search(rf"\b{s}\b", t["body"])]
    if sets:
        half = "it says something of the rule with the switch on, so it is not (c); how much is left without the off half is RR-5's to see"
        return ["a", first, "with " + ", ".join(sets) + " on", "stays for the rule itself; RR-5 takes the half with the switch off out", half if "moves_only" in name or "move_only" in name or "gate" in name else ""]
    return ["a", first, "the same rule; the test's world starts from the HTML's settings", "stays; RR-5 gives it a world at the app's settings", ""]

if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2:4], sys.argv[4], sys.argv[5])
