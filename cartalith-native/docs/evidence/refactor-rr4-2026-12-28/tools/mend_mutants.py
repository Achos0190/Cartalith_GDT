"""RR-4, after the independent check: the mutants its mends must turn red (`check.md`, `README.md`).

Usage: python -I mend_mutants.py <tree>/cartalith-native <out.tsv> [id ...]
<tree> is a scratch copy, never the worktree. A mutant is a list of exact literals, each once in its file, all put back in a
`finally`. Every program named runs whole or by filter; a program that prints no result is a fault, not a survivor
(`mutants.py::run`). `none` is the control. No test of class (c) counts."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from mutants import run  # noqa: E402

SAVE = [("cartalith-godot", "params_mapping", [])]
REGION = [("cartalith-engine", "engine_it", ["seam_fit::nothing_on_a_region_reaches_round_it"])]
RECORD = [("cartalith-engine", "stage_reference", ["worlds_at_the_apps_settings_are_as_recorded"])]
MOVE = [("cartalith-civ", "civ_it", ["golden_parity_timeline_collapse"])]
CIV_UNIT = [("cartalith-civ", "--lib", ["apply_resource_scarcity", "halo"])]
PLATES = [("cartalith-godot", "params_mapping", ["the_plate_count_ceiling"]), ("cartalith-engine", "--lib", ["plates::"]), ("cartalith-terrain", "terrain_it", ["golden_parity_infer"])]
PARAMS, RELIEF = "cartalith-engine/src/params.rs", "cartalith-engine/src/stages/relief.rs"
CIV = "cartalith-civ/src/"

def row(field, other):
    """A row's `get_fn` and `set_fn` on `other`. The two literals stand once each, in the row of `field`."""
    return [(f"get_fn: |p| Value::Bool(p.{field})", f"get_fn: |p| Value::Bool(p.{other})"), (f"p.{field} = v != 0.0", f"p.{other} = v != 0.0")]
def swap(a, b):
    return row(a, b) + row(b, a)

M = [  # id, what it breaks, file under crates/, edits, groups of programs, a group for each call
 ("none", "nothing", None, [], [SAVE, REGION, RECORD, MOVE, CIV_UNIT, PLATES]),
 ("save-dome-maar", "`volc.kind_dome` and `volc.kind_maar` swapped", PARAMS, swap("volc.kind_dome", "volc.kind_maar"), [SAVE]),
 ("save-relief-ceiling", "`tect.orogen_relief` and `tect.high_ceiling` swapped", PARAMS, swap("tect.orogen_relief", "tect.high_ceiling"), [SAVE]),
 ("save-wall-bank", "`urban_wall_hug` and `urban_riverbank` swapped", PARAMS, swap("urban_wall_hug", "urban_riverbank"), [SAVE]),
 ("save-relief-model", "`relief_model` reaches `geology_processes`", PARAMS, row("relief_model", "geology_processes"), [SAVE]),
 ("save-rough-basin", "`rough_routing` and `basin_routing` swapped (no row of the save table)", PARAMS, swap("rough_routing", "basin_routing"), [SAVE, [("cartalith-godot", "params_it", [])], [("cartalith-engine", "--lib", ["params"])]]),
 ("region-crater", "a crater goes round a region", RELIEF, [("        impact_field,\n        p.world && p.seam_fit,\n    );", "        impact_field,\n        p.seam_fit,\n    );")], [REGION, RECORD]),
 ("region-caldera", "a caldera is cut round a region", RELIEF, [("p.volc.age_weathering, p.world && p.seam_fit, room)", "p.volc.age_weathering, p.seam_fit, room)")], [REGION, RECORD]),
 ("region-super", "a supervolcano goes round a region", RELIEF, [("aged, p.world && p.seam_fit);", "aged, p.seam_fit);")], [REGION, RECORD]),
 ("region-volcano", "a volcano in a province goes round a region", RELIEF, [("                volcano_trace.as_mut(),\n                p.tect.orogen_relief,\n                world && p.seam_fit,\n            );\n        } else {", "                volcano_trace.as_mut(),\n                p.tect.orogen_relief,\n                p.seam_fit,\n            );\n        } else {")], [REGION, RECORD]),
 ("region-age", "the crust's age is measured round a region", "cartalith-engine/src/stages/substrate.rs", [("build_age_field(gw, gh, &stress.boundary_mask, p.world && p.seam_fit)", "build_age_field(gw, gh, &stress.boundary_mask, p.seam_fit)")], [REGION, RECORD]),
 ("region-valley", "a valley goes round a region", "cartalith-engine/src/stages/carve.rs", [("        let wraps = world && p.seam_fit;", "        let wraps = p.seam_fit;")], [REGION, RECORD]),
 ("migrate-beta", "`CIV_MIGRATE_BETA` 1.5 to 1.6", CIV + "timeline.rs", [("pub const CIV_MIGRATE_BETA: f64 = 1.5;", "pub const CIV_MIGRATE_BETA: f64 = 1.6;")], [MOVE]),
 ("migrate-round", "a migrant never goes the short way round a planet", CIV + "timeline.rs", [("            if world_wrap {\n                dx = js_min(dx, gw - dx);\n            }\n            let dy = places[i].y as f64 - places[j].y as f64;\n            let d_km = js_max(1e-6, js_hypot(dx, dy) * cell_km);\n            dist_w[j]", "            if world_wrap && false {\n                dx = js_min(dx, gw - dx);\n            }\n            let dy = places[i].y as f64 - places[j].y as f64;\n            let d_km = js_max(1e-6, js_hypot(dx, dy) * cell_km);\n            dist_w[j]")], [MOVE]),
 ("ore-rank", "ore just under the sea ranks with the land's", CIV + "lib.rs", [("(field[i] as f64) >= sea && arr[i] > 0.0)\n        .map(|i| arr[i] as f64)", "(field[i] as f64) >= sea - 0.01 && arr[i] > 0.0)\n        .map(|i| arr[i] as f64)")], [CIV_UNIT]),
 ("ore-share", "ground just under the sea counts as land for the share", CIV + "lib.rs", [("        .filter(|&&h| (h as f64) >= sea)\n        .count();\n    let keep", "        .filter(|&&h| (h as f64) >= sea - 0.01)\n        .count();\n    let keep")], [CIV_UNIT]),
 ("outline-class", "the least outline of a label by class, 1.0 to 1.1", CIV + "labels.rs", [("f64::max(1.0, font_px * self.halo / self.size)", "f64::max(1.1, font_px * self.halo / self.size)")], [CIV_UNIT]),
 ("outline-arc", "the least outline of a curved label, 1.0 to 1.1", CIV + "labels.rs", [("f64::max(1.0, size_px * 0.16)", "f64::max(1.1, size_px * 0.16)")], [CIV_UNIT]),
 ("plates-row", "the most plates a user can set, 40 to 39", PARAMS, [('key: "tect.plates", group: "tectonics", kind: Kind::Int, min: 4.0, max: 40.0', 'key: "tect.plates", group: "tectonics", kind: Kind::Int, min: 4.0, max: 39.0')], [PLATES]),
 ("plates-width", "the most plates by the map's width, 40 to 39", "cartalith-engine/src/plates.rs", [("clamp(4.0, 40.0)", "clamp(4.0, 39.0)")], [PLATES]),
 ("plates-import", "the most plates of an imported map, 40 to 39", "cartalith-terrain/src/infer.rs", [("as i64).clamp(6, 40) as usize", "as i64).clamp(6, 39) as usize")], [PLATES]),
]

def main(root, out, ids):
    rows = [l.rstrip("\n").split("\t") for l in open(out, encoding="utf8")][1:] if os.path.exists(out) else []
    for i, what, file, edits, progs in M:
        if ids and i not in ids:
            continue
        path = file and f"{root}/crates/{file}"
        raw = path and open(path, "rb").read()
        try:
            if path:
                nl = "\r\n" if b"\r\n" in raw else "\n"
                places = []  # found in the file as it was, so a swap does not undo itself
                for a, b in edits:
                    a, b = (s.replace("\n", nl).encode() for s in (a, b))
                    assert raw.count(a) == 1, (i, a, raw.count(a))
                    places.append((raw.index(a), len(a), b))
                t = raw
                for at, size, b in sorted(places, reverse=True):
                    t = t[:at] + b + t[at + size:]
                open(path, "wb").write(t)
            red, n = [], 0
            for group in progs:
                r, k = run(root, group)
                red, n = (None if red is None or r is None else red + r), n + k
        finally:
            if path:
                open(path, "wb").write(raw)
        say = "BUILD_ERROR" if red is None else f"{len(red)} of {n}"
        print(i, "|", say, "|", ", ".join(red or []), flush=True)
        rows = [r for r in rows if r[0] != i] + [[i, what, file or "", say, ", ".join(red or [])]]
        with open(out, "w", encoding="utf8", newline="\n") as f:
            f.writelines("\t".join(r) + "\n" for r in [["id", "what it breaks", "file", "red", "which tests"], *rows])

if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3:])
