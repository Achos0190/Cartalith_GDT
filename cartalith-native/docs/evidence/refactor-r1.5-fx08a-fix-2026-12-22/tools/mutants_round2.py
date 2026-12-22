"""Mutants of the second round (faults A, B and C, the smaller ones, "Center landmasses" turning everything, NQ-5's wiring),
through the machinery of `mutants_fix.py`: one switched build, killed by the first of the unit tests, the named cases, the
keep gate; "d:" is the damaged-save probe.

usage: python -I mutants_round2.py apply | restore | run <out file> [name ...]"""
import io, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
src = io.open(HERE + "/mutants_fix.py", encoding="utf-8").read()
head, rest = src.split("# --- fix 1\n", 1)
exec(head)
E = "C:/cw/fx08/cartalith-native/crates/cartalith-engine/src/center.rs"
R, C = S+"paint_bridge.rs", S+"infra_tools_bridge.rs"
env = lambda n: f'std::env::var("FX08_MUT").is_ok_and(|m| m == "{n}")'
M["empty_grid_not_skipped"] = (E, "    if grid.len() == gw * gh {\n", f"    if {env('empty_grid_not_skipped')} || grid.len() == gw * gh {{\n", "bare")
# --- the layer over a turn
skip("layer_not_held", T, "            self.turned_civ = Some(c);\n", "turnremoved")
skip("network_not_turned", T, "            n.turn(|x| self.col(x));\n", "turnremoved")
skip("landmasses_not_followed", T, "        rk::turn_landmasses(c, lands);\n", "turnremoved")
skip("year_towns_not_turned", T, "            y.settlements.iter_mut().for_each(|s| s.placement.x = self.col(s.placement.x));\n", "turnfaction")
expr("year_borders_not_turned", T, "TerritoryFrame::Key(k) => turn_grid(k,", "TerritoryFrame::Key(k) if MUT => k.clear(),\n                TerritoryFrame::Key(k) => turn_grid(k,", "turnfaction")
expr("held_layer_not_saved", P, "        let layer = self.turned_civ.as_ref()", "        let layer = self.turned_civ.as_ref().filter(|_| !MUT)", "turnfaction")
expr("held_years_borders_not_saved", P, "        claims: civ.timeline.iter().filter_map(claims).collect(),", "        claims: if MUT { Default::default() } else { civ.timeline.iter().filter_map(claims).collect() },", "turnfaction")
expr("borders_not_turned", T, "            if e.territory_paint.cells().is_some() {", "            if !MUT && e.territory_paint.cells().is_some() {", "centre")
# --- the smaller ones
expr("two_on_one_spot", K, "            gone.insert(i);\n            // Not generated in this world, then", "            if !MUT {\n                gone.insert(i);\n            }\n            // Not generated in this world, then", "put")
expr("taken_edit_lost", K, "            parked.extend(back.remove(&i)", "            parked.extend(back.remove(&i).filter(|_| !MUT)", "put")
skip("clear_ways_not_recorded", L, "            civ.places.ways_cleared = true;\n", "removals")
expr("old_save_row_missing", K, "    if places.is_some_and(|p| p.network.is_none()", "    if !MUT && places.is_some_and(|p| p.network.is_none()", "g:")
expr("undo_survives_a_turn", L, "            // Every step on these stacks holds the map as it lay before.\n            self.undo.clear();\n", "            // Every step on these stacks holds the map as it lay before.\n            if !MUT {\n                self.undo.clear();\n            }\n", "turnundo")
expr("mark_undo_survives_a_turn", L, "            self.anno_undo.clear();\n            self.sphere_undo.clear();\n            self.sphere_redo = None;\n            self.name_styles.undo = None;\n", "            if !MUT {\n                self.anno_undo.clear();\n            }\n            self.sphere_undo.clear();\n            self.sphere_redo = None;\n            self.name_styles.undo = None;\n", "turnundo")
# --- every mark, at once
for n, a in {
    "t_labels": "            e.labels.iter_mut().for_each(|l| l.x = t.x(l.x));\n",
    "t_icons": "        self.icons.iter_mut().flat_map(|e| e.icons.iter_mut()).for_each(|c| c.x = t.x(c.x));\n",
    "t_pins": "        self.pois.iter_mut().for_each(|q| q.x = t.x(q.x));\n",
    "t_ways": "            e.ways.iter_mut().for_each(|w| w.brks = t.line(&mut w.pts, &w.brks));\n",
    "t_routes": "            e.routes.iter_mut().for_each(|r| r.brks = t.line(&mut r.pts, &r.brks));\n",
    "t_journeys": "            e.journeys.iter_mut().for_each(|j| t.journey(j));\n",
    "t_region": "                e.region = Some(r);\n",
    "t_forced_lakes": "            turn_grid(m.as_mut_slice(), gw, gh, t.off as isize);\n",
}.items():
    skip(n, T, a, "together")
expr("t_label_edits", T, "                t.label_key(k)\n            });\n            rekey(&mut e.style.locks", "                if MUT { k.to_string() } else { t.label_key(k) }\n            });\n            rekey(&mut e.style.locks", "together")
expr("t_landmark_names", T, "            rekey(m, |k, _| t.landmark_key(k));\n", "            rekey(m, |k, _| if MUT { k.to_string() } else { t.landmark_key(k) });\n", "together")
expr("t_conflicts", T, "            if !t.line(&mut c.points, &[]).is_empty() {", "            if !MUT && !t.line(&mut c.points, &[]).is_empty() {", "together")
expr("t_colour_marks", T, ".flat_map(|m| t.mark(m, self.map_width_km)).collect();", ".flat_map(|m| if MUT { vec![m.clone()] } else { t.mark(m, self.map_width_km) }).collect();", "together")
expr("t_frozen_towns", T, "serde_json::json!([self.col(x), y]);", "serde_json::json!([if MUT { x } else { self.col(x) }, y]);", "together")
expr("t_town_pins", T, "            a.at.0 = (a.at.0 - self.off", "            a.at.0 = (a.at.0 - if MUT { 0 } else { 1 } * self.off", "together")
expr("t_paint", R, "                cells(l.cells_mut(n));\n", "                if !MUT {\n                    cells(l.cells_mut(n));\n                }\n", "together")
skip("t_paint_gate", R, "        self.set_water_mask(gate);\n", "together")
expr("t_sculpt_draft", L, "            self.turn_sculpt_draft(r.offset);\n", "            if !MUT {\n                self.turn_sculpt_draft(r.offset);\n            }\n", "together")
expr("t_one_side_of_the_edge", T, "                if b.w > 0 && b.h > 0 {", "                if b.w > 0 && b.h > 0 && !(MUT && dx > 0.0) {", "together")
skip("t_resupply_stops", T, "        j.resupply_stops.iter_mut().for_each(|s| s.x = self.x(s.x));\n", "together")
expr("turned_twice", B, "        let (id, on_land) = (self.world_id(), self.marks_on_land());\n", "        if MUT && self.height_log.turned() {\n            let off = self.height_log.total_offset() % (self.gw as usize);\n            self.pois.iter_mut().for_each(|q| q.x = (q.x - off as f64).rem_euclid(f64::from(self.gw)));\n        }\n        let (id, on_land) = (self.world_id(), self.marks_on_land());\n", "together")
# --- NQ-5
expr("open_reads_unrepaired", L, "        let (save, legacy, report) = match cartalith_io::read_project_repaired(", "        let read = if MUT { cartalith_io::read_project } else { cartalith_io::read_project_repaired };\n        let (save, legacy, report) = match read(", "d:")
expr("project_open_says_nothing", P, "        let mut data = match cartalith_io::read_project_repaired(", "        let read = if MUT { cartalith_io::project::read_project } else { cartalith_io::read_project_repaired };\n        let mut data = match read(", "d:")
expr("damaged_atlas_stays", L, "        if repaired {\n            self.atlas_clear();", "        if repaired && !MUT {\n            self.atlas_clear();", "d:")
expr("note_keeps_thin_space", S+"vault_bridge.rs", "cartalith_civ::landmark::plain_numbers(&lm.causal.join(\" \\u{2192} \"))", "if MUT { lm.causal.join(\" \\u{2192} \") } else { cartalith_civ::landmark::plain_numbers(&lm.causal.join(\" \\u{2192} \")) }", "")
TAIL = src[src.index("TAIL = '''") + 10:src.index("'''\nrd = ")]
FILES = [K, B, T, L, P, E, R, C, S+"vault_bridge.rs"]
FILES = [f for f in FILES if any(v[0] == f for v in M.values()) or f == L]
body = src[src.index("rd = lambda p"):].replace("FILES = [K, B, T, L, P]\n", "")
body = body.replace('    if cases != "g:":', '''    if cases == "d:":
        d = sh("C:/cw/fx08_dam.sh", mut=name)
        f = [l.strip() for l in d.split("\\n") if "FAIL:" in l]
        return "" if "damaged saves: PASS" in d else "damaged saves: " + (f[0][:140] if f else "did not finish")
    if cases != "g:":''').replace('if "regenkeep cases: PASS" not in c:', 'if "regenkeep cases: PASS" not in c or "FAIL:" in c:').replace('"regen_", "project_bridge", "civ_merge"', '"regen_", "project_bridge", "civ_merge", "vault_bridge", "export_raster"').replace("81 mutants", "mutants")
exec(body)
